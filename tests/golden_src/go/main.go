// Generates tests/golden_go.txt for tigr_random from Go's standard math/rand/v2 (go1.27.4).
// Run: go run . > ../../golden_go.txt
package main

import (
	"fmt"
	"math"
	"math/rand/v2"
	"strings"
)

func emit(name string, vals ...string) {
	fmt.Println(name + " " + strings.Join(vals, " "))
}

func u(v uint64) string { return fmt.Sprint(v) }
func i(v int64) string  { return fmt.Sprint(v) }

type src interface{ Uint64() uint64 }

func derived(name string, mk func() *rand.Rand) {
	r := mk()
	n := func(k int, f func() string) []string {
		out := make([]string, k)
		for x := range out {
			out[x] = f()
		}
		return out
	}
	emit(name+".uint64", n(16, func() string { return u(r.Uint64()) })...)
	emit(name+".uint32", n(16, func() string { return u(uint64(r.Uint32())) })...)
	emit(name+".int64", n(16, func() string { return i(r.Int64()) })...)
	emit(name+".int32", n(16, func() string { return i(int64(r.Int32())) })...)
	emit(name+".int", n(16, func() string { return i(int64(r.Int())) })...)
	emit(name+".uint", n(8, func() string { return u(uint64(r.Uint())) })...)
	emit(name+".float64", n(16, func() string { return u(math.Float64bits(r.Float64())) })...)
	emit(name+".float32", n(16, func() string { return u(uint64(math.Float32bits(r.Float32()))) })...)
	for _, k := range []int{1, 2, 3, 5, 6, 7, 8, 10, 100, 1000, 65537, 1 << 20, 1<<31 - 1} {
		k := k
		emit(fmt.Sprintf("%s.intn.%d", name, k), n(16, func() string { return i(int64(r.IntN(k))) })...)
	}
	for _, k := range []int64{1, 3, 10, 1 << 32, 1<<32 + 1, 1_000_000_007_000_000, 1 << 62, 1<<63 - 1} {
		k := k
		emit(fmt.Sprintf("%s.int64n.%d", name, k), n(16, func() string { return i(r.Int64N(k)) })...)
	}
	for _, k := range []uint64{1, 3, 10, 1 << 32, 1<<32 + 1, 1 << 40, 1<<63 + 5, math.MaxUint64, math.MaxUint64 - 1} {
		k := k
		emit(fmt.Sprintf("%s.uint64n.%d", name, k), n(16, func() string { return u(r.Uint64N(k)) })...)
	}
	for _, k := range []uint32{1, 2, 3, 10, 1000, 1 << 31, 3_000_000_000, math.MaxUint32} {
		k := k
		emit(fmt.Sprintf("%s.uint32n.%d", name, k), n(16, func() string { return u(uint64(r.Uint32N(k))) })...)
	}
	for _, k := range []int32{1, 3, 100, math.MaxInt32} {
		k := k
		emit(fmt.Sprintf("%s.int32n.%d", name, k), n(16, func() string { return i(int64(r.Int32N(k))) })...)
	}
	for _, k := range []int{0, 1, 2, 3, 5, 10, 33, 100, 1000} {
		p := r.Perm(k)
		out := make([]string, len(p))
		for x, v := range p {
			out[x] = fmt.Sprint(v)
		}
		emit(fmt.Sprintf("%s.perm.%d", name, k), out...)
	}
	for _, k := range []int{0, 1, 2, 7, 50} {
		a := make([]int, k)
		for x := range a {
			a[x] = x * 10
		}
		r.Shuffle(k, func(x, y int) { a[x], a[y] = a[y], a[x] })
		out := make([]string, k)
		for x, v := range a {
			out[x] = fmt.Sprint(v)
		}
		emit(fmt.Sprintf("%s.shuffle.%d", name, k), out...)
	}
}

// fresh runs the float generators from a new generator, so a test needs no replay of earlier draws.
func fresh(name string, mk func() *rand.Rand) {
	n := func(k int, f func(r *rand.Rand) string) []string {
		r := mk()
		out := make([]string, k)
		for x := range out {
			out[x] = f(r)
		}
		return out
	}
	emit(name+".fresh.float64", n(16, func(r *rand.Rand) string { return u(math.Float64bits(r.Float64())) })...)
	emit(name+".fresh.float32", n(16, func(r *rand.Rand) string { return u(uint64(math.Float32bits(r.Float32()))) })...)
	emit(name+".fresh.norm", n(2000, func(r *rand.Rand) string { return u(math.Float64bits(r.NormFloat64())) })...)
	emit(name+".fresh.exp", n(2000, func(r *rand.Rand) string { return u(math.Float64bits(r.ExpFloat64())) })...)
}

func main() {
	pcgs := [][2]uint64{{0, 0}, {1, 2}, {42, 54}, {0xdeadbeefcafef00d, 0x0123456789abcdef}, {math.MaxUint64, math.MaxUint64}}
	for _, s := range pcgs {
		s := s
		name := fmt.Sprintf("pcg.%d.%d", s[0], s[1])
		p := rand.NewPCG(s[0], s[1])
		out := make([]string, 32)
		for x := range out {
			out[x] = u(p.Uint64())
		}
		emit(name+".raw", out...)
	}
	for _, s := range pcgs[1:4] {
		s := s
		mk := func() *rand.Rand { return rand.New(rand.NewPCG(s[0], s[1])) }
		derived(fmt.Sprintf("pcg.%d.%d", s[0], s[1]), mk)
		fresh(fmt.Sprintf("pcg.%d.%d", s[0], s[1]), mk)
	}
	var seeds [3][32]byte
	for x := 0; x < 32; x++ {
		seeds[1][x] = byte(x)
		seeds[2][x] = byte(255 - 7*x)
	}
	copy(seeds[0][:], "chacha8 seed for tigr-random!!!!")
	for si, sd := range seeds {
		sd := sd
		name := fmt.Sprintf("chacha8.%d", si)
		c := rand.NewChaCha8(sd)
		// 1000 raw words cover every refill and reseed boundary (3 reseed rounds)
		out := make([]string, 1000)
		for x := range out {
			out[x] = u(c.Uint64())
		}
		emit(name+".raw", out...)
		c2 := rand.NewChaCha8(sd)
		for _, k := range []int{1, 3, 8, 13, 64, 67} {
			b := make([]byte, k)
			c2.Read(b)
			o := make([]string, k)
			for x, v := range b {
				o[x] = fmt.Sprint(v)
			}
			emit(fmt.Sprintf("%s.read%d", name, k), o...)
		}
		if si < 2 {
			mk := func() *rand.Rand { return rand.New(rand.NewChaCha8(sd)) }
			derived(name, mk)
			fresh(name, mk)
		}
	}
}
