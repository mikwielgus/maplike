<!--
SPDX-FileCopyrightText: 2026 maplike contributors

SPDX-License-Identifier: MIT OR Apache-2.0
-->

[![Repository](https://img.shields.io/badge/repository-GitHub-0FBF3E)](https://github.com/mikwielgus/maplike)
[![Docs](https://docs.rs/maplike/badge.svg)](https://docs.rs/maplike/)
[![Crates.io](https://img.shields.io/crates/v/maplike.svg)](https://crates.io/crates/maplike)
[![MSRV](https://img.shields.io/crates/msrv/maplike.svg)](https://blog.rust-lang.org/2025/12/11/Rust-1.92.0/)
[![MIT OR Apache 2.0](https://img.shields.io/crates/l/maplike.svg)](#licence)

# maplike

Rust traits for abstract containers and operations over them.

With this library, you can write code that is generic over various built-in,
standard library, and third-party containers, including collections, and
primitives. You can have the same code work on both on `BTreeMap` and `HashMap`,
and in many cases also on `Vec`, `VecDeque`, `LinkedList`, `Option`, `Box`,
`Rc`, `Arc` and more.

See the [Supported containers](#supported-containers) section for a complete
list of supported containers.

Basically, this is Python's
[collections.abc](https://docs.python.org/3/library/collections.abc.html), but
in Rust, and with traits not only for different kinds of containers, but also
for each operation. Essentially, every container, including non-collections, is
treated as if it was a map. If it is not really a map, then it is treated as if
its key type was `usize`, even when there can be at most only one element. Hence
the crate name, `maplike`.

The traits are implemented for many containers from `std` and third-party
crates. See the [Traits](#traits) section for a list of all available traits.

This crate is compatible with `no_std` and
[`serde`](https://crates.io/crates/serde) and contains no `unsafe` code. MSRV
is 1.92.

If you are looking for abstract number traits instead of or in addition
to abstract container traits, also check out another crate of ours,
[`numlike`](https://github.com/mikwielgus/numlike).

## Usage

### Adding dependency

First, add `maplike` as a dependency to your `Cargo.toml`:

```toml
[dependencies]
maplike = { version = "0.18.2", features = ["derive"] }
```

The `derive` feature flag is only needed if you want to
derive the `Keyed` trait using derive macro
[`#[derive(Keyed)]`](https://docs.rs/maplike/latest/maplike/derive.Keyed.html).

### Usage examples

`maplike`'s container traits allow you to write functions that are generic
over many different collection types. A single collection trait like
[`Get`](https://docs.rs/maplike/latest/maplike/ops/trait.Get.html) is enough to
abstract over `Vec`s, arrays, and maps alike.

```rust
use std::collections::{BTreeMap, HashMap};

use maplike::ops::Get;

// Generic over any collection implementing the `Get` trait.
fn get_second_element<C: Get<usize>>(collection: &C) -> Option<&C::Value> {
    collection.get(&1)
}

// `get_second_element()` works for `Vec`s, arrays, `BTreeMap`s, `HashMap`s with
// the very same code.
assert_eq!(get_second_element(&vec![10, 20, 30]), Some(&20));
assert_eq!(get_second_element(&[10, 20, 30]), Some(&20));
assert_eq!(get_second_element(&BTreeMap::from([(0, 10), (1, 20)])), Some(&20));
assert_eq!(get_second_element(&HashMap::from([(0, 10), (1, 20)])), Some(&20));
```

An abstract container trait can bundle together several traits for container
methods together in one short bound. For example, an abstract collection trait
[`Veclike`](https://docs.rs/maplike/latest/maplike/abc/trait.Veclike.html) joins
together
[`Get`](https://docs.rs/maplike/latest/maplike/ops/trait.Get.html),
[`Set`](https://docs.rs/maplike/latest/maplike/ops/trait.Set.html),
[`Push`](https://docs.rs/maplike/latest/maplike/ops/trait.Push.html),
[`Pop`](https://docs.rs/maplike/latest/maplike/ops/trait.Pop.html),
[`Clear`](https://docs.rs/maplike/latest/maplike/ops/trait.Clear.html),
[`Len`](https://docs.rs/maplike/latest/maplike/ops/trait.Len.html),
[`Capacity`](https://docs.rs/maplike/latest/maplike/ops/trait.Capacity.html), and
[`Index`](https://doc.rust-lang.org/std/ops/trait.Index.html), thus allowing
for code that is generic over
[`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html),
[`VecDeque`](https://doc.rust-lang.org/alloc/collections/vec_deque/struct.VecDeque.html),
`smallvec::SmallVec`,
[`thin_vec::ThinVec`](https://docs.rs/thin-vec/latest/thin_vec/struct.ThinVec.html),
[`tinyvec::ArrayVec`](https://docs.rs/tinyvec/latest/tinyvec/struct.ArrayVec.html), and
[`tinyvec::TinyVec`](https://docs.rs/tinyvec/latest/tinyvec/enum.TinyVec.html).

```rust
use maplike::abc::{Keyed, Veclike};
use maplike::ops::{Clear, Push};

// This function is generic over any `Veclike` collection. The `Veclike` bound
// provides `.clear()`, `.push()` and many other methods at once.
fn replace_all<C: Veclike<usize, Value = i32>>(collection: &mut C, values: &[i32]) {
    collection.clear();
    for &value in values {
        collection.push(value);
    }
}

// `replace_all()` now works for any `Veclike` collection.

// Works on `Vec`,
let mut vec = Vec::new();
replace_all(&mut vec, &[1, 2, 3]);
assert_eq!(vec, [1, 2, 3]);
replace_all(&mut vec, &[4, 5, 6]);
assert_eq!(vec, [4, 5, 6]);

#[cfg(feature = "smallvec")]
{
    use smallvec::SmallVec;

    // Works on `smallvec::SmallVec`.
    let mut small_vec: SmallVec<[i32; 8]> = SmallVec::new();
    replace_all(&mut small_vec, &[7, 8, 9]);
    assert_eq!(small_vec.as_slice(), [7, 8, 9]);
}

#[cfg(feature = "thin-vec")]
{
    use thin_vec::ThinVec;

    // Works on `thin_vec::ThinVec`.
    let mut thin_vec = ThinVec::new();
    replace_all(&mut thin_vec, &[7, 8, 9]);
    assert_eq!(thin_vec.as_slice(), [7, 8, 9]);
}

#[cfg(feature = "tinyvec")]
{
    use tinyvec::{ArrayVec, TinyVec};

    // Works on `tinyvec::ArrayVec`.
    let mut tiny_array_vec: ArrayVec<[i32; 8]> = ArrayVec::new();
    replace_all(&mut tiny_array_vec, &[7, 8, 9]);
    assert_eq!(tiny_array_vec.as_slice(), [7, 8, 9]);

    // Works on `tinyvec::TinyVec`.
    let mut tiny_vec: TinyVec<[i32; 8]> = TinyVec::new();
    replace_all(&mut tiny_vec, &[10, 11, 12]);
    assert_eq!(tiny_vec.as_slice(), [10, 11, 12]);
}

// NOTE: `arrayvec::ArrayVec` and `arrayvec::ArrayString` are not `Veclike`
// because they do not implement `Index`.
```

## Traits

### Constructors

This crate provides traits for constructors common to many collections:

[`.with_capacity()`](https://docs.rs/maplike/latest/maplike/ctors/trait.WithCapacity.html#tymethod.with_capacity),
[`.with_hasher()`](https://docs.rs/maplike/latest/maplike/ctors/trait.WithHasher.html#tymethod.with_hasher),
[`.with_capacity_and_hasher()`](https://docs.rs/maplike/latest/maplike/ctors/trait.WithCapacityAndHasher.html#tymethod.with_capacity_and_hasher),
and
[`.with_one()`](https://docs.rs/maplike/latest/maplike/ctors/trait.WithOne.html#tymethod.with_one).

### Operations

We provide traits for common operations over map-like, set-like,
array-like, and vec-like data structures:

[`.assign()`](https://docs.rs/maplike/latest/maplike/ops/trait.Assign.html#tymethod.assign),
[`.contains_key()`](https://docs.rs/maplike/latest/maplike/ops/trait.ContainsKey.html#tymethod.contains_key),
[`.get()`](https://docs.rs/maplike/latest/maplike/ops/trait.Get.html#tymethod.get),
[`.set()`](https://docs.rs/maplike/latest/maplike/ops/trait.Set.html#tymethod.set),
[`.set_or_expand_to()`](https://docs.rs/maplike/latest/maplike/ops/trait.SetOrExpandTo.html#tymethod.set_or_expand_to),
[`.modify()`](https://docs.rs/maplike/latest/maplike/ops/trait.Modify.html#tymethod.modify),
[`.insert()`](https://docs.rs/maplike/latest/maplike/ops/trait.Insert.html#tymethod.insert),
[`.checked_insert()`](https://docs.rs/maplike/latest/maplike/ops/trait.CheckedInsert.html#tymethod.checked_insert),
[`.remove()`](https://docs.rs/maplike/latest/maplike/ops/trait.Remove.html#tymethod.remove),
[`.swap_remove()`](https://docs.rs/maplike/latest/maplike/ops/trait.SwapRemove.html#tymethod.swap_remove),
[`.shift_remove()`](https://docs.rs/maplike/latest/maplike/ops/trait.ShiftRemove.html#tymethod.shift_remove),
[`.push()`](https://docs.rs/maplike/latest/maplike/ops/trait.Push.html#tymethod.push),
[`.checked_push()`](https://docs.rs/maplike/latest/maplike/ops/trait.CheckedPush.html#tymethod.checked_push),
[`.pop()`](https://docs.rs/maplike/latest/maplike/ops/trait.Pop.html#tymethod.pop),
[`.put()`](https://docs.rs/maplike/latest/maplike/ops/trait.Put.html#tymethod.put),
[`.clear()`](https://docs.rs/maplike/latest/maplike/ops/trait.Clear.html#tymethod.clear),
[`.len()`](https://docs.rs/maplike/latest/maplike/ops/trait.Len.html#tymethod.len),
[`.capacity()`](https://docs.rs/maplike/latest/maplike/ops/trait.Capacity.html#tymethod.capacity),
[`.resize()`](https://docs.rs/maplike/latest/maplike/ops/trait.Resize.html#tymethod.resize),
[`.values()`](https://docs.rs/maplike/latest/maplike/iter/trait.Values.html#tymethod.values),
[`.into_values()`](https://docs.rs/maplike/latest/maplike/iter/trait.IntoValues.html#tymethod.into_values),
[`.iter()`](https://docs.rs/maplike/latest/maplike/iter/trait.Iter.html#tymethod.iter), and
[`.into_iter()`](https://docs.rs/maplike/latest/maplike/iter/trait.IntoIter.html#tymethod.into_iter).

For bidirectional maps, there are also variants of the get and remove operations
by left and right key:
[`.get_by_left()`](https://docs.rs/maplike/latest/maplike/ops/trait.GetByLeft.html#tymethod.get_by_left),
[`.get_by_right()`](https://docs.rs/maplike/latest/maplike/ops/trait.GetByRight.html#tymethod.get_by_right),
[`.remove_by_left()`](https://docs.rs/maplike/latest/maplike/ops/trait.RemoveByLeft.html#tymethod.remove_by_left),
[`.remove_by_right()`](https://docs.rs/maplike/latest/maplike/ops/trait.RemoveByRight.html#tymethod.remove_by_right).

### Entry API

We provide generic
[Entry](https://docs.rs/maplike/latest/maplike/entry/trait.Entry.html) API for
types that have an Entry API:
[`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html),
[`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html),
[`hashbrown::HashMap`](https://docs.rs/hashbrown/latest/hashbrown/struct.HashMap.html),
and
[`indexmap::IndexMap`](https://docs.rs/indexmap/latest/indexmap/map/struct.IndexMap.html).

### Containers

For brevity and convenience, we also provide abstract container traits:
[`Container`](https://docs.rs/maplike/latest/maplike/abc/trait.Container.html),
[`Keyed`](https://docs.rs/maplike/latest/maplike/abc/trait.Keyed.html),
[`Scalarlike`](https://docs.rs/maplike/latest/maplike/abc/trait.Scalarlike.html),
and particularly abstract collection traits
[`Maplike`](https://docs.rs/maplike/latest/maplike/abc/trait.Maplike.html),
[`Setlike`](https://docs.rs/maplike/latest/maplike/abc/trait.Setlike.html),
[`Arraylike`](https://docs.rs/maplike/latest/maplike/abc/trait.Arraylike.html), and
[`Veclike`](https://docs.rs/maplike/latest/maplike/abc/trait.Veclike.html) that
join together traits of multiple operations.

## Supported containers

### Standard library

Rust's standard library containers are supported via built-in convenience
implementations:

- [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), gated by the `std` feature (enabled by default);
- [`HashSet`](https://doc.rust-lang.org/stable/std/collections/struct.HashSet.html), gated by the `std` feature (enabled by default);
- [`BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html), gated by the `alloc` feature (enabled by default);
- [`BTreeSet`](https://doc.rust-lang.org/stable/std/collections/struct.BTreeSet.html), gated by the `alloc` feature (enabled by default);
- [`Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html), gated by the `alloc` feature (enabled by default);
- [`VecDeque`](https://doc.rust-lang.org/alloc/collections/vec_deque/struct.VecDeque.html), gated by the `alloc` feature (enabled by default);
- [`LinkedList`](https://doc.rust-lang.org/alloc/collections/linked_list/struct.LinkedList.html), gated by the `alloc` feature (enabled by default);
- [`Box`](https://doc.rust-lang.org/std/boxed/struct.Box.html), gated by the `alloc` feature (enabled by default);
- [`Rc`](https://doc.rust-lang.org/std/rc/struct.Rc.html) and its weak pointer,
  [`std::rc::Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html), both
  gated by the `alloc` feature (enabled by default);
- [`Arc`](https://doc.rust-lang.org/std/sync/struct.Arc.html)
  and its weak pointer,
  [`std::sync::Weak`](https://doc.rust-lang.org/std/sync/struct.Weak.html), both
  gated by the `std` feature (enabled by default);
- [`Option`](https://doc.rust-lang.org/std/option/enum.Option.html), not feature-gated;

Naturally, since `HashMap` and `HashSet` are supported, so are aliases
[`rustc_hash::FxHashMap`](https://docs.rs/rustc-hash/2.1.3/rustc_hash/type.FxHashMap.html) and
[`rustc_hash::FxHashSet`](https://docs.rs/rustc-hash/2.1.3/rustc_hash/type.FxHashSet.html).

### Primitives

All Rust's scalar types (`i8`, `i16`, `i32`, `i64`, `i128`, `isize`, `u8`,
`u16`, `u32`, `u64`, `u128`, `usize`, `f32`, `f64`, `char`, `bool`, `()`) are
supported and treated as single-element, `usize`-keyed maps.

Rust's compound types (arrays, tuples, slices) are supported and treated as
`usize`-keyed maps.

### `maplike`'s types

`maplike` provides and supports its own generic type,
[`One`](https://docs.rs/maplike/latest/maplike/struct.One.html), for a
collection that always has only one element. Think `Option`, but without `None`.
Or `Box`, but without pointer indirection, behaving like a collection despite
holding a value not reference, allocated on the stack.

Wrap your value in this type if you need to treat it as a single-element,
`usize`-keyed map and your type does not happen to be a Rust primitive.

### Third-party types

In addition to the standard library, `maplike` has built-in feature-gated
trait implementations for data structures from certain external crates:

- [`bidimap::BiBTreeMap`](https://docs.rs/bidimap/latest/bidimap/), gated by
  the `bidimap` feature flag, and
  [`bidimap::BiHashMap`](https://docs.rs/bidimap/latest/bidimap/), which is
  additionally gated by the `std` feature flag.
  [`bidimap`](https://github.com/urschrei/bidimap)
  is a maintained fork of the currently unmaintained
  [`bimap`](https://github.com/brson/bimap) crate;
- [`hashbrown::HashMap`](https://docs.rs/hashbrown/latest/hashbrown/struct.HashMap.html)
  and [`hashbrown::HashSet`](https://docs.rs/hashbrown/latest/hashbrown/struct.HashSet.html),
  gated by the `hashbrown` feature flag;
- [`indexmap::IndexMap`](https://docs.rs/indexmap/latest/indexmap/map/struct.IndexMap.html)
  and [`indexmap::IndexSet`](https://docs.rs/indexmap/latest/indexmap/set/struct.IndexSet.html),
  gated by the `indexmap` feature flag;
- [`vecmap::VecMap`](https://docs.rs/vecmap-rs/latest/vecmap/struct.VecMap.html)
  and [`vecmap::VecSet`](https://docs.rs/vecmap-rs/latest/vecmap/struct.VecSet.html),
  gated by the `vecmap` feature flag;
- [`rstar::RTree`](https://docs.rs/rstar/0.13.0/rstar/index.html), gated by the
  `rstar` feature flag;
- [`slab::Slab`](https://docs.rs/slab/latest/slab/), gated by the `slab`
  feature flag (`Insert` and `CheckedInsert` are not implemented; see
  [Technical sidenotes](#technical-sidenotes));
- [`slotmap::SlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.SlotMap.html),
  [`slotmap::DenseSlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.DenseSlotMap.html),
  and [`slotmap::SecondaryMap`](https://docs.rs/slotmap/latest/slotmap/struct.SecondaryMap.html),
  gated by the `slotmap` feature flag, and also
  [`slotmap::SparseSecondaryMap`](https://docs.rs/slotmap/latest/slotmap/struct.SparseSecondaryMap.html),
  which is additionally gated by the `std` feature flag;
  [`slotmap::HopSlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.HopSlotMap.html)
  is not implemented because it's deprecated;
- [`stable_vec::StableVec`](https://docs.rs/stable-vec/latest/stable_vec/),
  gated by the `stable-vec` feature flag;
- [`thunderdome::Arena`](https://docs.rs/thunderdome/latest/thunderdome/),
  gated by the `thunderdome` feature flag;
- [`arrayvec::ArrayVec`](https://docs.rs/arrayvec/latest/arrayvec/struct.ArrayVec.html)
  and [`arrayvec::ArrayString`](https://docs.rs/arrayvec/latest/arrayvec/struct.ArrayString.html),
  gated by the `arrayvec` feature flag (individual vec-like traits, but not
  [`Veclike`](https://docs.rs/maplike/latest/maplike/ops/trait.Veclike.html), because
  `arrayvec` types do not implement
  [`Index`](https://doc.rust-lang.org/std/ops/trait.Index.html));
- [`heapless::Deque`](https://docs.rs/heapless/latest/heapless/struct.Deque.html),
  [`heapless::IndexMap`](https://docs.rs/heapless/latest/heapless/struct.IndexMap.html),
  [`heapless::IndexSet`](https://docs.rs/heapless/latest/heapless/struct.IndexSet.html),
  [`heapless::LinearMap`](https://docs.rs/heapless/latest/heapless/struct.LinearMap.html),
  and [`heapless::Vec`](https://docs.rs/heapless/latest/heapless/struct.Vec.html),
  gated by the `heapless` feature flag (some traits are not implemented due to
  limitations of finite-size types and to avoid panics);
- `smallvec::SmallVec`, gated by the `smallvec` feature flag;
- [`thin_vec::ThinVec`](https://docs.rs/thin-vec/latest/thin_vec/struct.ThinVec.html),
  gated by the `thin-vec` feature flag;
- [`tinyvec::ArrayVec`](https://docs.rs/tinyvec/latest/tinyvec/struct.ArrayVec.html),
  and [`tinyvec::TinyVec`](https://docs.rs/tinyvec/latest/tinyvec/enum.TinyVec.html),
  gated by the `tinyvec` feature flag;
- geometry types from [`geo`](https://docs.rs/geo)/[`geo-types`](https://docs.rs/geo-types),
  gated by the `geo` feature flag:
  [`Coord`](https://docs.rs/geo/latest/geo/struct.Coord.html),
  [`Point`](https://docs.rs/geo/latest/geo/struct.Point.html),
  [`Line`](https://docs.rs/geo/latest/geo/struct.Line.html),
  [`Rect`](https://docs.rs/geo/latest/geo/struct.Rect.html),
  [`Triangle`](https://docs.rs/geo/latest/geo/struct.Triangle.html),
  [`Polygon`](https://docs.rs/geo/latest/geo/struct.Polygon.html), and
  [`Geometry`](https://docs.rs/geo/latest/geo/enum.Geometry.html)
  are treated as single-element, `usize`-keyed maps;
  [`LineString`](https://docs.rs/geo/latest/geo/struct.LineString.html),
  [`MultiPoint`](https://docs.rs/geo/latest/geo/struct.MultiPoint.html),
  [`MultiLineString`](https://docs.rs/geo/latest/geo/struct.MultiLineString.html),
  [`MultiPolygon`](https://docs.rs/geo/latest/geo/struct.MultiPolygon.html), and
  [`GeometryCollection`](https://docs.rs/geo/latest/geo/struct.GeometryCollection.html)
  are treated as `usize`-keyed vec-like maps of their elements;

For some examples of practical use, see the
[examples](https://github.com/mikwielgus/undoredo/tree/develop/examples)
directory of the [`undoredo`](https://github.com/mikwielgus/undoredo) crate.

### Technical sidenotes

Unlike maps and sets, not all stable vector data
structures allow insertion and removal at arbitrary indexes regardless of
whether they are vacant, occupied or out of bounds. For `StableVec`, we managed
to implement inserting at out-of-bound indexes by changing the length before
insertion using the
[`.reserve_for()`](https://docs.rs/stable-vec/latest/stable_vec/struct.StableVecFacade.html#method.reserve_for)
method. For `thunderdome::Arena`, we insert at arbitrary key directly via the
[`.insert_at()`](https://docs.rs/thunderdome/latest/thunderdome/struct.Arena.html#method.insert_at)
method.

For `Slab`, an interface to insert at an arbitrary key is missing apparently
[because](https://github.com/tokio-rs/slab/issues/117#issuecomment-1159741097)
the [freelist](https://en.wikipedia.org/wiki/Free_list) `Slab` uses to keep
track of its vacant indexes is only singly-linked, not doubly-linked. Inserting
an element at an arbitrary vacant index would require removing that index from
the freelist. But since there is no backwards link available at a given key,
doing so would require traversing the freelist from the beginning to find the
position of the previous node, which would incur a slow `O(n)` time cost.

For `SlotMap` and `DenseSlotMap`, keys are generated by the map on insertion
and cannot be chosen by the caller, so there is likewise no way to insert at an
arbitrary key.

Because of that, we do not implement
[`Insert`](https://docs.rs/maplike/latest/maplike/ops/trait.Insert.html)
or [`CheckedInsert`](https://docs.rs/maplike/latest/maplike/ops/trait.CheckedInsert.html)
for `Slab`, `SlotMap`, or `DenseSlotMap`, unlike other traits (and therefore
they are also not
[`Maplike`](https://docs.rs/maplike/latest/maplike/abc/trait.Maplike.html)).

### Projects based on `maplike`

This library is maintained and champaigned (aka.
[dogfooded](https://en.wikipedia.org/wiki/Eating_your_own_dog_food)) as
a dependency by its authors, who use it for container-generic code in the
following crates:
- [`undoredo`](https://github.com/mikwielgus/undoredo), a versatile crate for
  implementing Undo/Redo and non-linear history tree using sparse deltas (diffs),
  snapshots, or commands on arbitrary data structures;
- [`multi_bimap`](https://github.com/mikwielgus/multi_bimap), a crate
  implementing many-to-many bidirectional map using two antiparallel internal
  containers chosen by the user;
- [`rstared`](https://github.com/mikwielgus/rstared), a simple Rust decorator to
  add a passively listening R-tree (`rstar::RTree`) to many standard library and
  third-party collection types;
- [`dcel`](https://github.com/mikwielgus/dcel), a crate that implements the
  half-edge data structure (aka. doubly connected edge list, DCEL) generically
  over its underlying containers.

## Feature flags

The feature flags are [documented at
docs.rs](https://docs.rs/maplike/latest/maplike/#feature-flags).

