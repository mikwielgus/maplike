// SPDX-FileCopyrightText: 2025 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Individual container operation traits.

use core::borrow::Borrow;

use crate::abc::{Container, Keyed};

/// Replace self with a new value.
///
/// # Examples
///
/// ```
/// use maplike::ops::Assign;
/// use std::collections::HashMap;
///
/// // `.assign()` replaces the whole value with a new one.
///
/// // Works for scalars.
/// let mut count = 1;
/// count.assign(42);
/// assert_eq!(count, 42);
///
/// // Works for tuples.
/// let mut point = (1, 2);
/// point.assign((10, 20));
/// assert_eq!(point, (10, 20));
///
/// // Works for `Vec`.
/// let mut vec = vec![1, 2, 3];
/// vec.assign(vec![4, 5, 6]);
/// assert_eq!(vec, [4, 5, 6]);
///
/// // Works for `HashMap`.
/// let mut map = HashMap::from([(1, 2.0)]);
/// map.assign(HashMap::from([(3, 4.0), (5, 6.0)]));
/// assert_eq!(map.get(&3), Some(&4.0));
/// assert_eq!(map.get(&1), None);
/// ```
pub trait Assign<V = Self> {
    /// Replace self with a new value.
    fn assign(&mut self, value: V);
}

impl<V: Keyed> Assign for V {
    #[inline(always)]
    fn assign(&mut self, value: V) {
        *self = value;
    }
}

/// Returns true if the container contains a value under the specified key.
///
/// # Examples
///
/// ```
/// use maplike::ops::ContainsKey;
/// use std::collections::{BTreeMap, HashMap};
///
/// // Generic over any collection implementing `ContainsKey`.
/// fn contains_second_element<C: ContainsKey<usize>>(collection: &C) -> bool {
///     collection.contains_key(&1)
/// }
///
/// // `contains_second_element()` works for `Vec`.
/// assert!(contains_second_element(&vec![10, 20, 30]));
///
/// // `contains_second_element()` works for `[T; N]`.
/// assert!(contains_second_element(&[10, 20, 30]));
///
/// // `contains_second_element()` works for `HashMap`.
/// assert!(contains_second_element(&HashMap::from([(0, 10), (1, 20)])));
///
/// // `contains_second_element()` works for `BTreeMap`.
/// assert!(contains_second_element(&BTreeMap::from([(0, 10), (1, 20)])));
/// ```
pub trait ContainsKey<K: ?Sized>: Keyed {
    /// Returns true if the container contains a value under the specified key.
    fn contains_key(&self, key: &K) -> bool;
}

/// Returns a reference to the value corresponding to the key.
///
/// # Examples
///
/// ```
/// use maplike::ops::Get;
/// use std::collections::{BTreeMap, HashMap};
///
/// // Generic over any collection implementing `Get`.
/// fn get_second_element<C: Get<usize>>(collection: &C) -> Option<&C::Value> {
///     collection.get(&1)
/// }
///
/// // `get_second_element()` works for `Vec`.
/// assert_eq!(get_second_element(&vec![10, 20, 30]), Some(&20));
///
/// // `get_second_element()` works for `[T; N]`.
/// assert_eq!(get_second_element(&[10, 20, 30]), Some(&20));
///
/// // `get_second_element()` works for `HashMap`.
/// assert_eq!(
///     get_second_element(&HashMap::from([(0, 10), (1, 20)])),
///     Some(&20),
/// );
///
/// // `get_second_element()` works for `BTreeMap`.
/// assert_eq!(
///     get_second_element(&BTreeMap::from([(0, 10), (1, 20)])),
///     Some(&20),
/// );
/// ```
pub trait Get<K: ?Sized>: Keyed {
    /// Returns a reference to the value corresponding to the key.
    fn get(&self, key: &K) -> Option<&Self::Value>;
}

/// Returns a reference to the right value corresponding to the given left value
/// in a bidirectional map.
///
/// Should be only implemented only for bidirectional maps (not for
/// unidirectional maps) along with [`GetByRight::get_by_right()`], and should
/// behave identically to [`Get`].
///
/// # Examples
///
/// ```
/// use maplike::ops::GetByLeft;
///
/// #[cfg(feature = "bidimap")]
/// {
///     use bidimap::{BiBTreeMap, BiHashMap};
///
///     // Works for `BiBTreeMap`.
///     let mut btreemap = BiBTreeMap::<String, i32>::new();
///     btreemap.insert("east".to_string(), 1);
///     btreemap.insert("west".to_string(), 2);
///     assert_eq!(btreemap.get_by_left("east"), Some(&1));
///
///     // Works for `BiHashMap`.
///     let mut hashmap = BiHashMap::<String, i32>::new();
///     hashmap.insert("east".to_string(), 1);
///     hashmap.insert("west".to_string(), 2);
///     assert_eq!(hashmap.get_by_left("west"), Some(&2));
/// }
/// ```
pub trait GetByLeft<K: ?Sized>: Keyed {
    /// Returns a reference to the right value corresponding to the given left value.
    ///
    /// Should be only implemented only for bidirectional maps (not for
    /// unidirectional maps) along with [`GetByRight::get_by_right()`], and
    /// should behave identically to [`Get`].
    fn get_by_left(&self, key: &K) -> Option<&Self::Value>;
}

/// Returns a reference to the left value corresponding to the given right value
/// in a bidirectional map.
///
/// Should be only implemented only for bidirectional maps (not for
/// unidirectional maps) along with [`GetByLeft::get_by_left()`].
///
/// Note that key and value are unusually inverted here: `Self::Value` is
/// actually the key, while `K` is the value.
///
/// # Examples
///
/// ```
/// use maplike::ops::GetByRight;
///
/// #[cfg(feature = "bidimap")]
/// {
///     use bidimap::{BiBTreeMap, BiHashMap};
///
///     // Works for `BiBTreeMap`.
///     let mut btreemap = BiBTreeMap::<String, i32>::new();
///     btreemap.insert("east".to_string(), 1);
///     btreemap.insert("west".to_string(), 2);
///     assert_eq!(btreemap.get_by_right(&2), Some(&"west".to_string()));
///
///     // Works for `BiHashMap`.
///     let mut hashmap = BiHashMap::<String, i32>::new();
///     hashmap.insert("east".to_string(), 1);
///     hashmap.insert("west".to_string(), 2);
///     assert_eq!(hashmap.get_by_right(&1), Some(&"east".to_string()));
/// }
/// ```
pub trait GetByRight<K: ?Sized, Q: ?Sized = <Self as Container>::Value>: Keyed
where
    Self::Value: Borrow<Q>,
{
    /// Returns a reference to the right value corresponding to the given left value.
    ///
    /// Should be only implemented only for bidirectional maps (not for
    /// unidirectional maps) along with [`GetByLeft::get_by_left()`].
    ///
    /// Note that key and value are unusually inverted here: `Self::Value` is
    /// actually the key, while `K` is the value.
    fn get_by_right(&self, key: &Q) -> Option<&K>;
}

/// Set the value of an already existing element under a key.
///
/// Unlike [`insert`](Insert::insert), the key must already exist in the
/// container.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Set};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `Vec`.
/// let mut vec = vec![1.0, 2.0, 3.0];
/// vec.set(1, 20.0);
/// assert_eq!(vec.get(&1), Some(&20.0));
///
/// // Works for `[T; N]`.
/// let mut arr = [1.0, 2.0, 3.0];
/// arr.set(1, 20.0);
/// assert_eq!(arr.get(&1), Some(&20.0));
///
/// // Works for `HashMap`.
/// let mut hash_map = HashMap::from([(1, 2.0), (2, 3.0)]);
/// hash_map.set(1, 20.0);
/// assert_eq!(hash_map.get(&1), Some(&20.0));
///
/// // Works for `BTreeMap`.
/// let mut btree_map = BTreeMap::from([(1, 2.0), (2, 3.0)]);
/// btree_map.set(1, 20.0);
/// assert_eq!(btree_map.get(&1), Some(&20.0));
/// ```
pub trait Set<K>: Keyed {
    /// Return type of [`set`](Set::set).
    type Output;

    /// Set the value of an already existing element under a key.
    ///
    /// Unlike [`insert`](Insert::insert), the key must already exist in the
    /// container.
    fn set(&mut self, key: K, value: Self::Value) -> Self::Output;
}

/// If key is in range, set the value. Otherwise, expand collection by repeating
/// value until key.
///
/// For map-like and set-like data structures, this is the same as just
/// an insert.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, SetOrExpandTo};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `Vec`.
/// let mut vec = vec![1.0, 2.0];
/// vec.set_or_expand_to(4, 5.0);
/// assert_eq!(vec.get(&4), Some(&5.0));
/// assert_eq!(vec.len(), 5); // Vec is extended: there are two additional elements.
///
/// // Works for `HashMap`.
/// let mut hash_map = HashMap::from([(1, 2.0), (2, 3.0)]);
/// hash_map.set_or_expand_to(4, 5.0);
/// assert_eq!(hash_map.get(&4), Some(&5.0));
/// assert_eq!(hash_map.len(), 3);
///
/// // Works for `BTreeMap`.
/// let mut btree_map = BTreeMap::from([(1, 2.0), (2, 3.0)]);
/// btree_map.set_or_expand_to(4, 5.0);
/// assert_eq!(btree_map.get(&4), Some(&5.0));
/// assert_eq!(btree_map.len(), 3);
/// ```
pub trait SetOrExpandTo<K>: Keyed {
    /// Return type of [`set_or_expand_to`](SetOrExpandTo::set_or_expand_to).
    type Output;

    /// If key is in range, set the value. Otherwise, expand collection by repeating
    /// value until key.
    ///
    /// For map-like and set-like data structures, this is the same as just
    /// an insert.
    fn set_or_expand_to(&mut self, key: K, value: Self::Value) -> Self::Output;
}

/// Modify the value under key with a closure.
///
/// This is useful if something always has to be done before or after the
/// modification to maintain an invariant.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Modify};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `Vec`.
/// let mut vec = vec![1.0, 2.0, 3.0];
/// vec.modify(&1, |value| *value *= 10.0);
/// assert_eq!(vec.get(&1), Some(&20.0));
///
/// // Works for `[T; N]`.
/// let mut arr = [1.0, 2.0, 3.0];
/// arr.modify(&1, |value| *value *= 10.0);
/// assert_eq!(arr.get(&1), Some(&20.0));
///
/// // Works for `HashMap`.
/// let mut hash_map = HashMap::from([(1, 2.0), (2, 3.0)]);
/// hash_map.modify(&1, |value| *value *= 10.0);
/// assert_eq!(hash_map.get(&1), Some(&20.0));
///
/// // Works for `BTreeMap`.
/// let mut btree_map = BTreeMap::from([(1, 2.0), (2, 3.0)]);
/// btree_map.modify(&1, |value| *value *= 10.0);
/// assert_eq!(btree_map.get(&1), Some(&20.0));
/// ```
pub trait Modify<K: ?Sized>: Keyed {
    /// Modify the value under key with a closure.
    ///
    /// This is useful if something always has to be done before or after the
    /// modification to maintain an invariant.
    fn modify<F>(&mut self, key: &K, f: F)
    where
        F: FnMut(&mut Self::Value);
}

/// Insert a new key-value pair into the container at an arbitrary key.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Insert};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `HashMap`.
/// let mut hashmap = HashMap::new();
/// Insert::insert(&mut hashmap, 1, 2.0);
/// assert_eq!(hashmap.get(&1), Some(&2.0));
///
/// // Works for `BTreeMap`.
/// let mut btreemap = BTreeMap::new();
/// Insert::insert(&mut btreemap, 1, 2.0);
/// assert_eq!(btreemap.get(&1), Some(&2.0));
/// ```
pub trait Insert<K>: Keyed {
    /// Return type of [`insert`](Insert::insert).
    type Output;

    /// Insert a new key-value pair into the container at an arbitrary key.
    fn insert(&mut self, key: K, value: Self::Value) -> Self::Output;
}

/// Insert a new key-value pair into the container at an arbitrary key, without
/// ever panicking.
///
/// For Rust's standard library maps and sets this is the same as a plain
/// insert, but for `Vec`s and some heapless data structures insertion can
/// actually fail due to running out of space.
///
/// # Examples
///
/// ```
/// use maplike::ops::{CheckedInsert, Get};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `HashMap`.
/// let mut hashmap = HashMap::new();
/// assert_eq!(hashmap.checked_insert(1, 2.0), Some(None));
/// assert_eq!(hashmap.get(&1), Some(&2.0));
///
/// // Works for `BTreeMap`.
/// let mut btreemap = BTreeMap::new();
/// assert_eq!(btreemap.checked_insert(1, 2.0), Some(None));
/// assert_eq!(btreemap.get(&1), Some(&2.0));
/// ```
pub trait CheckedInsert<K>: Keyed {
    /// Inner return type of [`checked_insert`](CheckedInsert::checked_insert).
    type Output;

    /// Insert a new key-value pair into the container at an arbitrary key,
    /// without ever panicking.
    ///
    /// For Rust's standard library maps and sets this is the same as a plain
    /// insert, but for `Vec`s and some heapless data structures insertion can
    /// actually fail due to running out of space.
    fn checked_insert(&mut self, key: K, value: Self::Value) -> Option<Self::Output>;
}

/// Remove an element under a key from the collection, returning the value
/// at the key if the key was previously in the map. Other keys are not
/// invalidated.
///
/// [`Vec`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html) obviously does
/// not implement this trait because its element removal methods,
/// [`Vec::remove()`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.remove)
/// and
/// [`Vec::swap_remove()`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.swap_remove),
/// invalidate existing indices.
///
/// If you need this trait on a contiguous data type with constant-time
/// insertion, lookup, and removal, try
/// [`stable_vec::StableVec`](https://docs.rs/stable-vec/latest/stable_vec/type.StableVec.html),
/// [`thunderdome::Arena`](https://docs.rs/thunderdome/latest/thunderdome/struct.Arena.html),
/// [`slab::Slab`](https://docs.rs/slab/latest/slab/struct.Slab.html),
/// [`slotmap::SlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.SlotMap.html),
/// or [`slotmap::DenseSlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.DenseSlotMap.html).
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Remove};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `HashMap`.
/// let mut hashmap = HashMap::from([(1, 2.0), (2, 3.0)]);
/// assert_eq!(hashmap.remove(&1), Some(2.0));
/// assert_eq!(hashmap.get(&1), None);
///
/// // Works for `BTreeMap`.
/// let mut btreemap = BTreeMap::from([(1, 2.0), (2, 3.0)]);
/// assert_eq!(btreemap.remove(&1), Some(2.0));
/// assert_eq!(btreemap.get(&1), None);
/// ```
pub trait Remove<K: ?Sized>: Keyed {
    /// Return type of [`remove`](Remove::remove).
    type Output;

    /// Remove an element under a key from the collection, returning the value
    /// at the key if the key was previously in the map. Other keys are not
    /// invalidated.
    ///
    /// [`Vec`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html) obviously
    /// does not implement this trait because its element removal methods,
    /// [`Vec::remove()`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.remove)
    /// and
    /// [`Vec::swap_remove()`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.swap_remove),
    /// invalidate existing indices.
    ///
    /// If you need this trait on a contiguous data type with constant-time
    /// insertion, lookup, and removal, try
    /// [`stable_vec::StableVec`](https://docs.rs/stable-vec/latest/stable_vec/type.StableVec.html),
    /// [`thunderdome::Arena`](https://docs.rs/thunderdome/latest/thunderdome/struct.Arena.html),
    /// [`slab::Slab`](https://docs.rs/slab/latest/slab/struct.Slab.html),
    /// [`slotmap::SlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.SlotMap.html),
    /// or [`slotmap::DenseSlotMap`](https://docs.rs/slotmap/latest/slotmap/struct.DenseSlotMap.html).
    fn remove(&mut self, key: &K) -> Self::Output;
}

/// Remove an element under a key by swapping it with the last element.
///
/// The value of the removed element is returned.
///
/// Unlike [`Remove::remove()`], this may invalidate other keys: the last
/// element is moved into the vacated slot (unless the removed key was already
/// last).
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Len, Push, SwapRemove};
///
/// let mut vec = Vec::new();
///
/// Push::push(&mut vec, 10);
/// Push::push(&mut vec, 20);
/// Push::push(&mut vec, 30);
/// Push::push(&mut vec, 40);
/// Push::push(&mut vec, 50);
///
/// assert_eq!(SwapRemove::swap_remove(&mut vec, &1), 20);
/// assert_eq!(Len::len(&vec), 4);
/// assert_eq!(vec.get(&0), Some(&10));
///
/// // Previously last element is now second, in place of the swap-removed
/// // element.
/// assert_eq!(vec.get(&1), Some(&50));
///
/// assert_eq!(vec.get(&2), Some(&30));
/// assert_eq!(vec.get(&3), Some(&40));
/// ```
pub trait SwapRemove<K: ?Sized>: Keyed {
    /// Return type of [`swap_remove`](SwapRemove::swap_remove).
    type Output;

    /// Remove an element under a key by swapping it with the last element.
    ///
    /// The value of the removed element is returned.
    ///
    /// Unlike [`Remove`], this may invalidate other keys: the last element is
    /// moved into the vacated slot (unless the removed key was already last).
    fn swap_remove(&mut self, key: &K) -> Self::Output;
}

/// Remove an element under a key and shift later elements to its place.
///
/// The value of the removed element is returned.
///
/// Unlike [`Remove`], this may invalidate other keys: every element after the
/// removed key is moved one slot toward the front.
///
/// Unlike [`SwapRemove`], the relative order of the remaining elements is
/// preserved.
///
/// This behaves the same as `Vec::remove()`, and as such has `O(n)` time
/// complexity. If plain `Remove::remove()` is not available, we recommend that
/// you use `SwapRemove::swap_remove()` instead, as it's `O(1)`, unless you need
/// to preserve the element order (which is rarely needed).
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Len, Push, ShiftRemove};
///
/// let mut vec = Vec::new();
///
/// Push::push(&mut vec, 10);
/// Push::push(&mut vec, 20);
/// Push::push(&mut vec, 30);
/// Push::push(&mut vec, 40);
/// Push::push(&mut vec, 50);
///
/// assert_eq!(ShiftRemove::shift_remove(&mut vec, &1), 20);
/// assert_eq!(Len::len(&vec), 4);
///
/// // The element before removee's slot stays where it was.
/// assert_eq!(vec.get(&0), Some(&10));
///
/// // Later elements are shifted to the left, preserving their order.
/// assert_eq!(vec.get(&1), Some(&30));
/// assert_eq!(vec.get(&2), Some(&40));
/// assert_eq!(vec.get(&3), Some(&50));
/// ```
pub trait ShiftRemove<K: ?Sized>: Keyed {
    /// Return type of [`shift_remove`](ShiftRemove::shift_remove).
    type Output;

    /// Remove an element under a key and shift later elements to its place.
    ///
    /// The value of the removed element is returned.
    ///
    /// Unlike [`Remove`], this may invalidate other keys: every element after the
    /// removed key is moved one slot toward the front.
    ///
    /// Unlike [`SwapRemove`], the relative order of the remaining elements is
    /// preserved.
    ///
    /// This behaves the same as `Vec::remove()`, and as such has `O(n)` time
    /// complexity. If plain `Remove::remove()` is not available, we recommend that
    /// you use `SwapRemove::swap_remove()` instead, as it's `O(1)`, unless you need
    /// to preserve the element order (which is rarely needed).
    fn shift_remove(&mut self, key: &K) -> Self::Output;
}

/// Remove the left and right values from pair corresponding to the given left
/// value in a bidirectional map.
///
/// Should be only implemented only for bidirectional maps (not for
/// unidirectional maps) along with [`RemoveByRight::remove_by_right()`], and
/// should behave identically to [`Remove`].
///
/// # Examples
///
/// ```
/// use maplike::ops::{GetByLeft, RemoveByLeft};
///
/// #[cfg(feature = "bidimap")]
/// {
///     use bidimap::{BiBTreeMap, BiHashMap};
///
///     // Works for `BiBTreeMap`.
///     let mut bibtreemap = BiBTreeMap::<String, i32>::new();
///     bibtreemap.insert("east".to_string(), 1);
///     bibtreemap.insert("west".to_string(), 2);
///     assert_eq!(RemoveByLeft::remove_by_left(&mut bibtreemap, "east"), Some(1));
///     assert_eq!(bibtreemap.get_by_left("east"), None);
///
///     // Works for `BiHashMap`.
///     let mut bihashmap = BiHashMap::<String, i32>::new();
///     bihashmap.insert("east".to_string(), 1);
///     bihashmap.insert("west".to_string(), 2);
///     assert_eq!(RemoveByLeft::remove_by_left(&mut bihashmap, "west"), Some(2));
///     assert_eq!(bihashmap.get_by_left("west"), None);
/// }
/// ```
pub trait RemoveByLeft<K: ?Sized>: Keyed {
    /// Remove the left and right values from pair corresponding to the given
    /// left value in a bidirectional map.
    ///
    /// Should be only implemented only for bidirectional maps (not for
    /// unidirectional maps) along with [`RemoveByRight::remove_by_right()`],
    /// and should behave identically to [`Remove`].
    fn remove_by_left(&mut self, key: &K) -> Option<Self::Value>;
}

/// Remove the left and right values from pair corresponding to the given right
/// value in a bidirectional map.
///
/// Should be only implemented only for bidirectional maps (not for
/// unidirectional maps) along with [`RemoveByLeft::remove_by_left()`].
///
/// Note that key and value are unusually inverted here: `Self::Value` is
/// actually the key, while `K` is the value.
///
/// # Examples
///
/// ```
/// use maplike::ops::{GetByRight, RemoveByRight};
///
/// #[cfg(feature = "bidimap")]
/// {
///     use bidimap::{BiBTreeMap, BiHashMap};
///
///     // Works for `BiBTreeMap`.
///     let mut bibtreemap = BiBTreeMap::<String, i32>::new();
///     bibtreemap.insert("east".to_string(), 1);
///     bibtreemap.insert("west".to_string(), 2);
///     assert_eq!(RemoveByRight::remove_by_right(&mut bibtreemap, &2), Some("west".to_string()));
///     assert_eq!(bibtreemap.get_by_right(&2), None);
///
///     // Works for `BiHashMap`.
///     let mut bihashmap = BiHashMap::<String, i32>::new();
///     bihashmap.insert("east".to_string(), 1);
///     bihashmap.insert("west".to_string(), 2);
///     assert_eq!(RemoveByRight::remove_by_right(&mut bihashmap, &1), Some("east".to_string()));
///     assert_eq!(bihashmap.get_by_right(&1), None);
/// }
/// ```
pub trait RemoveByRight<K, Q: ?Sized = <Self as Container>::Value>: Keyed
where
    Self::Value: Borrow<Q>,
{
    /// Remove the left and right values from pair corresponding to the given
    /// right value in a bidirectional map.
    ///
    /// Should be only implemented only for bidirectional maps (not for
    /// unidirectional maps) along with [`RemoveByLeft::remove_by_left()`].
    ///
    /// Note that key and value are unusually inverted here: `Self::Value` is
    /// actually the key, while `K` is the value.
    fn remove_by_right(&mut self, key: &Q) -> Option<K>;
}

/// Insert a value into the collection without specifying a key, returning
/// the key that was automatically generated.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Push};
/// use std::collections::VecDeque;
///
/// // Works for `Vec`.
/// let mut vec = Vec::new();
/// assert_eq!(Push::push(&mut vec, 1.0), 0);
/// assert_eq!(Push::push(&mut vec, 2.0), 1);
/// assert_eq!(vec.get(&1), Some(&2.0));
///
/// // Works for `VecDeque`.
/// let mut deque = VecDeque::new();
/// assert_eq!(deque.push(1.0), 0);
/// assert_eq!(deque.push(2.0), 1);
/// assert_eq!(Get::get(&deque, &1), Some(&2.0));
/// ```
pub trait Push: Container {
    /// Return type of [`push`](Push::push).
    type Output;

    /// Insert a value into the collection without specifying a key, returning
    /// the key that was automatically generated.
    fn push(&mut self, value: Self::Value) -> Self::Output;
}

/// Insert a value into the collection without specifying a key, returning
/// the key that was automatically generated. Never panics.
///
/// # Examples
///
/// ```
/// use maplike::ops::{CheckedPush, Get};
/// use std::collections::VecDeque;
///
/// // Works for `Vec`.
/// let mut vec = Vec::new();
/// assert_eq!(vec.checked_push(1.0), Some(0));
/// assert_eq!(vec.checked_push(2.0), Some(1));
/// assert_eq!(vec.get(&1), Some(&2.0));
///
/// // Works for `VecDeque`.
/// let mut deque = VecDeque::new();
/// assert_eq!(deque.checked_push(1.0), Some(0));
/// assert_eq!(deque.checked_push(2.0), Some(1));
/// assert_eq!(Get::get(&deque, &1), Some(&2.0));
/// ```
pub trait CheckedPush: Container {
    /// Inner return type of [`checked_push`](CheckedPush::checked_push).
    type Output;

    /// Insert a value into the collection without specifying a key, returning
    /// the key that was automatically generated. Never panics.
    fn checked_push(&mut self, value: Self::Value) -> Option<Self::Output>;
}

/// Remove the last element of the collection, returning it.
///
/// If `Push` is also implemented, calling `Pop` should revert the previous
/// pushes in their reversed order.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Pop, Push};
/// use std::collections::VecDeque;
///
/// // Works for `Vec`.
/// let mut vec = Vec::new();
/// Push::push(&mut vec, 1.0);
/// Push::push(&mut vec, 2.0);
/// assert_eq!(vec.pop(), Some(2.0));
/// assert_eq!(vec.pop(), Some(1.0));
///
/// // Works for `VecDeque`.
/// let mut deque = VecDeque::new();
/// deque.push(1.0);
/// deque.push(2.0);
/// assert_eq!(deque.pop(), Some(2.0));
/// assert_eq!(deque.pop(), Some(1.0));
/// ```
pub trait Pop: Container {
    /// Remove the last element of the collection, returning it.
    ///
    /// If `Push` is also implemented, calling `Pop` should revert the previous
    /// pushes in their reversed order.
    fn pop(&mut self) -> Option<Self::Value>;
}

/// Remove the maximum element of the collection, returning it.
///
/// # Examples
///
/// ```
/// use maplike::ops::{PopMax, Push};
/// use std::collections::BinaryHeap;
///
/// // Works for `BinaryHeap`.
/// let mut binaryheap = BinaryHeap::new();
///
/// BinaryHeap::push(&mut binaryheap, 1);
/// BinaryHeap::push(&mut binaryheap, 3);
/// BinaryHeap::push(&mut binaryheap, 2);
///
/// assert_eq!(binaryheap.pop_max(), Some(3));
/// assert_eq!(binaryheap.pop_max(), Some(2));
/// assert_eq!(binaryheap.pop_max(), Some(1));
/// ```
pub trait PopMax: Container {
    /// Remove the maximum element of the collection, returning it.
    fn pop_max(&mut self) -> Option<Self::Value>;
}

/// Put a new value in the container.
///
/// This is basically [`push`](Push::push), but unlike it:
///
/// - it also works for sets,
/// - it does not matter what is the key,
/// - in some containers, `.put()` may evict elements.
///
/// If the insertion has happened to evict (aka. override or displace) an existing element,
/// this element is returned.
///
/// # Examples
///
/// ```
/// use maplike::ops::Put;
/// use std::collections::HashSet;
///
/// // Works for `Vec`.
/// let mut vec = Vec::new();
/// assert_eq!(vec.put(1.0), None);
/// assert_eq!(vec.put(2.0), None);
/// assert_eq!(vec, [1.0, 2.0]);
///
/// // Works for `HashSet`.
/// let mut set = HashSet::new();
/// assert_eq!(set.put(1), None);
/// assert_eq!(set.put(2), None);
/// assert_eq!(set.len(), 2);
///
/// // Works for scalars.
/// let mut count = 1;
/// assert_eq!(count.put(42), Some(1));
/// assert_eq!(count, 42);
/// ```
pub trait Put<E> {
    /// Put a new value in the container.
    ///
    /// This is basically [`push`](Push::push), but unlike it:
    ///
    /// - it also works for sets,
    /// - it does not matter what is the key,
    /// - in some containers, `.put()` may evict elements.
    ///
    /// If the insertion has happened to evict (aka. override or displace) an existing element,
    /// this element is returned.
    fn put(&mut self, element: E) -> Option<E>;
}

/// Remove all elements from the container.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Clear, Get};
/// use std::collections::{BTreeMap, HashMap};
///
/// // Works for `Vec`.
/// let mut vec = vec![1.0, 2.0, 3.0];
/// vec.clear();
/// assert_eq!(vec.len(), 0);
///
/// // Works for `HashMap`.
/// let mut hashmap = HashMap::from([(1, 2.0), (2, 3.0)]);
/// hashmap.clear();
/// assert_eq!(hashmap.get(&1), None);
///
/// // Works for `BTreeMap`.
/// let mut btreemap = BTreeMap::from([(1, 2.0), (2, 3.0)]);
/// btreemap.clear();
/// assert_eq!(btreemap.get(&1), None);
/// ```
pub trait Clear {
    /// Remove all elements from the container.
    fn clear(&mut self);
}

/// Returns the number of elements in the container.
///
/// # Examples
///
/// ```
/// use maplike::ops::Len;
/// use std::collections::{HashMap, VecDeque};
///
/// // Works for `Vec`.
/// let vec = vec![1.0, 2.0, 3.0];
/// assert_eq!(vec.len(), 3);
///
/// // Works for `[T; N]`.
/// let arr = [1.0, 2.0, 3.0];
/// assert_eq!(arr.len(), 3);
///
/// // Works for `VecDeque`.
/// let deque = VecDeque::from([1.0, 2.0, 3.0]);
/// assert_eq!(deque.len(), 3);
///
/// // Works for `HashMap`.
/// let hashmap = HashMap::from([(1, 2.0), (2, 3.0)]);
/// assert_eq!(hashmap.len(), 2);
/// ```
// TODO: I'm silencing this for now because I haven't decided yet.
// Adding `.is_empty()` is to be reconsidered in the future.
#[allow(clippy::len_without_is_empty)]
pub trait Len {
    /// Returns the number of elements in the container.
    fn len(&self) -> usize;
}

/// Returns the total number of elements the container can hold without
/// reallocating or at all.
///
/// # Examples
///
/// ```
/// use maplike::ops::Capacity;
/// use std::collections::{HashMap, VecDeque};
///
/// // Works for `Vec`.
/// let vec = Vec::<f64>::with_capacity(3);
/// assert_eq!(vec.capacity(), 3);
///
/// // Works for `[T; N]`.
/// let arr = [1.0, 2.0, 3.0];
/// assert_eq!(arr.capacity(), 3);
///
/// // Works for `VecDeque`.
/// let deque = VecDeque::<f64>::with_capacity(3);
/// assert_eq!(deque.capacity(), 3);
///
/// // Works for `HashMap`.
/// let hashmap = HashMap::<usize, f64>::with_capacity(0);
/// assert_eq!(hashmap.capacity(), 0);
/// ```
pub trait Capacity {
    /// Returns the total number of elements the container can hold without
    /// reallocating or at all.
    fn capacity(&self) -> usize;
}

/// Resize the collection to the given length.
///
/// If `new_len` is greater than the current length, the collection is expanded
/// by cloning `value` until its length equals `new_len`.
///
/// If `new_len` is less than the current length, the collection is truncated.
///
/// # Examples
///
/// ```
/// use maplike::ops::{Get, Len, Resize};
///
/// // Works for `Vec`.
/// let mut vec = vec![1.0, 2.0];
/// vec.resize(4, 0.0);
/// assert_eq!(vec.len(), 4);
/// assert_eq!(vec.get(&3), Some(&0.0));
///
/// vec.resize(1, 0.0);
/// assert_eq!(vec.len(), 1);
/// assert_eq!(vec.get(&0), Some(&1.0));
/// ```
pub trait Resize: Container {
    /// Resize the collection to the given length.
    ///
    /// If `new_len` is greater than the current length, the collection is expanded
    /// by cloning `value` until its length equals `new_len`.
    ///
    /// If `new_len` is less than the current length, the collection is truncated.
    fn resize(&mut self, new_len: usize, value: Self::Value)
    where
        Self::Value: Clone;
}
