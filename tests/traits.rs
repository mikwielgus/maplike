// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

// This file was generated using Claude Opus 4.8 Medium and Cursor Grok 4.5 with
// many manual and automated modifications.

#![allow(dead_code)]
#![allow(unused_imports)]

use std::fmt::Debug;

use maplike::abc::Keyed;
use maplike::ctors::{WithCapacity, WithCapacityAndHasher, WithHasher, WithOne};
use maplike::entry::{CombinedEntry, Entry, OccupiedEntry, VacantEntry};
use maplike::iter::IntoIter;
use maplike::ops::{
    Assign, CheckedInsert, CheckedPush, Clear, ContainsKey, Get, GetByLeft, GetByRight, Insert,
    Len, Modify, Pop, Push, PushEvicting, Remove, RemoveByLeft, RemoveByRight, Resize, Set,
    ShiftRemove, SwapRemove,
};

trait FromUsize {
    fn from_usize(u: usize) -> Self;
}

impl FromUsize for () {
    fn from_usize(_: usize) {}
}

impl FromUsize for usize {
    fn from_usize(u: usize) -> usize {
        u
    }
}

impl FromUsize for i32 {
    fn from_usize(u: usize) -> i32 {
        u as i32
    }
}

impl FromUsize for String {
    fn from_usize(u: usize) -> String {
        u.to_string()
    }
}

impl FromUsize for (i32, i32) {
    fn from_usize(u: usize) -> (i32, i32) {
        (u as i32, 0)
    }
}

fn check_keyed<K, V, O, C>(mut c: C, expected_removed: O)
where
    K: FromUsize + Clone,
    V: FromUsize + Clone + PartialEq + Debug,
    O: PartialEq + Debug,
    C: Keyed<Key = K, Value = V>
        + ContainsKey<K>
        + Get<K>
        + Set<K>
        + Insert<K>
        + Remove<K, Output = O>
        + Clear
        + Len,
{
    let k1 = K::from_usize(1);
    let k2 = K::from_usize(2);
    let v1 = V::from_usize(10);
    let v2 = V::from_usize(20);

    assert_eq!(Len::len(&c), 0);
    assert_eq!(c.get(&k1), None);
    assert!(!c.contains_key(&k1));

    c.insert(k1.clone(), v1.clone());
    c.insert(k2.clone(), v2.clone());
    assert_eq!(Len::len(&c), 2);
    assert_eq!(c.get(&k1), Some(&v1));
    assert_eq!(c.get(&k2), Some(&v2));
    assert!(c.contains_key(&k1));
    assert!(c.contains_key(&k2));

    c.set(k1.clone(), v2.clone());
    assert_eq!(c.get(&k1), Some(&v2));

    assert_eq!(c.remove(&k1), expected_removed);
    assert_eq!(Len::len(&c), 1);
    assert_eq!(c.get(&k1), None);
    assert!(!c.contains_key(&k1));

    c.clear();
    assert_eq!(Len::len(&c), 0);
    assert_eq!(c.get(&k2), None);
    assert!(!c.contains_key(&k2));
}

fn check_entry<K, V, C>(mut c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug + Default,
    C: Keyed<Key = K, Value = V> + Entry<K> + Get<K> + Clear,
    for<'a> <C as Entry<K>>::Entry<'a>: CombinedEntry<'a, K, V>,
{
    let k = K::from_usize(1);
    let k2 = K::from_usize(2);

    assert_eq!(c.entry(k.clone()).key(), &k);

    *c.entry(k.clone()).or_insert(V::from_usize(10)) = V::from_usize(11);
    assert_eq!(c.get(&k), Some(&V::from_usize(11)));

    *c.entry(k.clone()).or_insert(V::from_usize(99)) = V::from_usize(12);
    assert_eq!(c.get(&k), Some(&V::from_usize(12)));

    *c.entry(k.clone()).or_insert_with(|| V::from_usize(13)) = V::from_usize(14);
    assert_eq!(c.get(&k), Some(&V::from_usize(14)));

    *c.entry(k2.clone()).or_insert_with_key(|key| {
        assert_eq!(key, &k2);
        V::from_usize(20)
    }) = V::from_usize(21);
    assert_eq!(c.get(&k2), Some(&V::from_usize(21)));

    c.entry(k.clone())
        .and_modify(|v| *v = V::from_usize(30))
        .or_insert(V::from_usize(31));
    assert_eq!(c.get(&k), Some(&V::from_usize(30)));

    c.clear();
    c.entry(k.clone())
        .and_modify(|v| *v = V::from_usize(40))
        .or_insert(V::from_usize(41));
    assert_eq!(c.get(&k), Some(&V::from_usize(41)));

    {
        let occupied = c.entry(k.clone()).insert_entry(V::from_usize(50));
        assert_eq!(OccupiedEntry::key(&occupied), &k);
        assert_eq!(OccupiedEntry::get(&occupied), &V::from_usize(50));
    }

    {
        let occupied = c.entry(k.clone()).insert_entry(V::from_usize(51));
        assert_eq!(OccupiedEntry::get(&occupied), &V::from_usize(51));
    }

    c.clear();
    assert_eq!(*c.entry(k.clone()).or_default(), V::default());
    assert_eq!(c.get(&k), Some(&V::default()));

    {
        let mut occupied = c.entry(k.clone()).insert_entry(V::from_usize(60));
        assert_eq!(
            OccupiedEntry::insert(&mut occupied, V::from_usize(61)),
            V::from_usize(60),
        );
        assert_eq!(OccupiedEntry::get(&occupied), &V::from_usize(61));

        *OccupiedEntry::get_mut(&mut occupied) = V::from_usize(62);
        assert_eq!(OccupiedEntry::get(&occupied), &V::from_usize(62));
    }

    c.clear();
    {
        let occupied = c.entry(k.clone()).insert_entry(V::from_usize(70));
        *OccupiedEntry::into_mut(occupied) = V::from_usize(71);
    }
    assert_eq!(c.get(&k), Some(&V::from_usize(71)));

    c.clear();
    {
        let occupied = c.entry(k.clone()).insert_entry(V::from_usize(80));
        assert_eq!(OccupiedEntry::remove(occupied), V::from_usize(80));
    }
    assert_eq!(c.get(&k), None);

    c.clear();
    {
        let occupied = c.entry(k.clone()).insert_entry(V::from_usize(90));
        assert_eq!(
            OccupiedEntry::remove_entry(occupied),
            (k.clone(), V::from_usize(90)),
        );
    }
    assert_eq!(c.get(&k), None);
}

fn check_checked_insert_map_at_key<K, V, C>(mut c: C, k: K)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + CheckedInsert<K, Output = Option<V>> + Get<K>,
{
    assert_eq!(c.checked_insert(k.clone(), V::from_usize(10)), Some(None));
    assert_eq!(c.get(&k), Some(&V::from_usize(10)));
    assert_eq!(
        c.checked_insert(k.clone(), V::from_usize(20)),
        Some(Some(V::from_usize(10)))
    );
    assert_eq!(c.get(&k), Some(&V::from_usize(20)));
}

fn check_checked_insert_map<K, V, C>(c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + CheckedInsert<K, Output = Option<V>> + Get<K>,
{
    check_checked_insert_map_at_key(c, K::from_usize(1));
}

fn check_checked_insert_set<K, C>(mut c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = ()> + CheckedInsert<K, Output = bool> + ContainsKey<K>,
{
    let k = K::from_usize(1);
    assert_eq!(c.checked_insert(k.clone(), ()), Some(true));
    assert!(c.contains_key(&k));
    assert_eq!(c.checked_insert(k.clone(), ()), Some(false));
}

fn check_modify<K, V, C>(mut c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + Insert<K> + Get<K> + Modify<K> + Clear,
{
    let k = K::from_usize(1);

    c.insert(k.clone(), V::from_usize(10));
    check_modify_at_key(c, k);
}

fn check_modify_at_key<K, V, C>(mut c: C, k: K)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + Get<K> + Modify<K> + Clear,
{
    c.modify(&k, |v| *v = V::from_usize(99));
    assert_eq!(c.get(&k), Some(&V::from_usize(99)));

    c.clear();
    assert_eq!(c.get(&k), None);
}

fn check_into_iter<K, V, C>(mut c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + Insert<K> + IntoIter<K>,
{
    c.insert(K::from_usize(1), V::from_usize(10));
    c.insert(K::from_usize(2), V::from_usize(20));
    c.insert(K::from_usize(3), V::from_usize(30));

    check_into_iter_three_pairs(c);
}

fn check_into_iter_three_pairs<K, V, C>(c: C)
where
    K: FromUsize + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + IntoIter<K>,
{
    let items: Vec<(K, V)> = IntoIter::into_iter(c).collect();

    assert_eq!(items.len(), 3);
    assert!(items.contains(&(K::from_usize(1), V::from_usize(10))));
    assert!(items.contains(&(K::from_usize(2), V::from_usize(20))));
    assert!(items.contains(&(K::from_usize(3), V::from_usize(30))));
}

fn check_assign<C>(initial: C, replacement: C)
where
    C: Assign + Clone + PartialEq + Debug,
{
    let mut c = initial;
    c.assign(replacement.clone());
    assert_eq!(c, replacement);
}

fn check_assign_no_partial_eq<K, V, C>(mut initial: C, mut replacement: C)
where
    V: FromUsize + PartialEq + Debug,
    C: Assign + Push<K, Output = K> + Get<K> + Len + Keyed<Key = K, Value = V>,
{
    // Yeah, some containers don't implement `PartialEq`. For these we test
    // `Assign` using this testing function, not `check_assign()`.

    initial.push(V::from_usize(5));
    let key = replacement.push(V::from_usize(7));
    initial.assign(replacement);
    assert_eq!(Get::get(&initial, &key), Some(&V::from_usize(7)));
    assert_eq!(Len::len(&initial), 1);
}

fn check_push_remove_into_iter<K, V, C>(mut c: C)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V>
        + Push<K, Output = K>
        + ContainsKey<K>
        + Get<K>
        + Remove<K, Output = Option<V>>
        + Len
        + IntoIter<K>,
{
    assert_eq!(Len::len(&c), 0);

    let k0 = c.push(V::from_usize(1));
    let k1 = c.push(V::from_usize(2));
    let k2 = c.push(V::from_usize(3));
    assert_eq!(Len::len(&c), 3);
    assert!(c.contains_key(&k0));
    assert_eq!(c.get(&k0), Some(&V::from_usize(1)));

    assert_eq!(c.remove(&k1), Some(V::from_usize(2)));
    assert!(!c.contains_key(&k1));
    assert_eq!(c.get(&k1), None);
    assert_eq!(c.get(&k2), Some(&V::from_usize(3)));
    assert_eq!(Len::len(&c), 2);

    let items: Vec<(K, V)> = IntoIter::into_iter(c).collect();
    assert_eq!(items.len(), 2);
    assert!(items.contains(&(k0, V::from_usize(1))));
    assert!(items.contains(&(k2, V::from_usize(3))));
}

fn check_insert_map_with_keys<K, V, C>(mut c: C, k0: K, k1: K, k2: K)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V>
        + ContainsKey<K>
        + Get<K>
        + Set<K, Output = Option<V>>
        + Modify<K>
        + Insert<K, Output = Option<V>>
        + Remove<K, Output = Option<V>>
        + Len
        + IntoIter<K>,
{
    assert_eq!(Len::len(&c), 0);
    assert!(!c.contains_key(&k0));

    assert_eq!(c.insert(k0.clone(), V::from_usize(10)), None);
    assert_eq!(c.insert(k1.clone(), V::from_usize(20)), None);
    assert!(c.contains_key(&k0));
    assert_eq!(c.get(&k0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&k1), Some(&V::from_usize(20)));
    assert_eq!(Len::len(&c), 2);

    assert_eq!(
        c.set(k0.clone(), V::from_usize(11)),
        Some(V::from_usize(10))
    );
    assert_eq!(c.get(&k0), Some(&V::from_usize(11)));

    c.modify(&k1, |v| *v = V::from_usize(21));
    assert_eq!(c.get(&k1), Some(&V::from_usize(21)));

    assert_eq!(c.insert(k2.clone(), V::from_usize(30)), None);
    assert_eq!(c.remove(&k1), Some(V::from_usize(21)));
    assert!(!c.contains_key(&k1));
    assert_eq!(Len::len(&c), 2);

    let items: Vec<(K, V)> = IntoIter::into_iter(c).collect();
    assert_eq!(items.len(), 2);
    assert!(items.contains(&(k0, V::from_usize(11))));
    assert!(items.contains(&(k2, V::from_usize(30))));
}

fn check_borrow_str<C>(mut c: C)
where
    C: Keyed<Key = String, Value = i32>
        + Insert<String>
        + Get<str>
        + Modify<str>
        + Remove<str, Output = Option<i32>>,
{
    c.insert("one".to_string(), 1);
    c.insert("two".to_string(), 2);

    assert_eq!(c.get("one"), Some(&1));
    assert_eq!(c.get("missing"), None);

    c.modify("two", |v| *v = 22);
    assert_eq!(c.get("two"), Some(&22));

    assert_eq!(c.remove("one"), Some(1));
    assert_eq!(c.get("one"), None);
}

fn check_push_put<K, V, C>(mut c: C)
where
    K: Clone,
    V: FromUsize + Clone + Ord + PartialEq + Debug,
    C: Keyed<Key = K, Value = V>
        + Push<K, Output = K>
        + Get<K>
        + Set<K>
        + Modify<K>
        + PushEvicting<V>
        + IntoIter<K>,
{
    let k0 = c.push(V::from_usize(10));
    let k1 = c.push(V::from_usize(20));

    assert_eq!(c.get(&k0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&k1), Some(&V::from_usize(20)));

    c.set(k0.clone(), V::from_usize(11));
    assert_eq!(c.get(&k0), Some(&V::from_usize(11)));

    c.modify(&k1, |v| *v = V::from_usize(21));
    assert_eq!(c.get(&k1), Some(&V::from_usize(21)));

    assert_eq!(c.push_evicting(V::from_usize(30)), None);

    let mut values: Vec<V> = IntoIter::into_iter(c).map(|(_, v)| v).collect();
    values.sort();
    assert_eq!(
        values,
        [V::from_usize(11), V::from_usize(21), V::from_usize(30),],
    );
}

fn check_with_one<E, V, C>(element: E, expected: V)
where
    V: PartialEq + Debug,
    C: Keyed<Value = V> + WithOne<E> + IntoIter<<C as Keyed>::Key>,
{
    let values: Vec<V> = IntoIter::into_iter(C::with_one(element))
        .map(|(_, value)| value)
        .collect();
    assert_eq!(values, [expected]);
}

fn check_with_capacity<C>()
where
    C: WithCapacity + Len,
{
    assert_eq!(Len::len(&C::with_capacity(8)), 0);
}

fn check_with_hasher<S, C>(hasher: S)
where
    C: WithHasher<S> + Len,
{
    assert_eq!(Len::len(&C::with_hasher(hasher)), 0);
}

fn check_with_capacity_and_hasher<S, C>(hasher: S)
where
    C: WithCapacityAndHasher<S> + Len,
{
    assert_eq!(Len::len(&C::with_capacity_and_hasher(8, hasher)), 0);
}

fn check_pushed_insert_remove<K, V, C>(mut c: C)
where
    K: Clone,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V>
        + Push<K, Output = K>
        + Get<K>
        + Insert<K>
        + Remove<K, Output = Option<V>>
        + Clear,
{
    let k0 = c.push(V::from_usize(10));

    assert_eq!(c.remove(&k0), Some(V::from_usize(10)));
    assert_eq!(c.get(&k0), None);

    c.insert(k0.clone(), V::from_usize(15));
    assert_eq!(c.get(&k0), Some(&V::from_usize(15)));

    c.clear();
    assert_eq!(c.get(&k0), None);
}

fn check_vec<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V> + CheckedPush<usize, Output = usize> + Pop + Len + Clear,
{
    c.checked_push(V::from_usize(10));
    c.checked_push(V::from_usize(20));
    c.checked_push(V::from_usize(30));
    assert_eq!(Len::len(&c), 3);

    c.clear();
    assert_eq!(Len::len(&c), 0);
}

fn check_checked_push_veclike<K, V, C>(c: C)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + CheckedPush<K, Output = K> + Get<K> + Len,
{
    check_checked_push_veclike_checked_push_only(c);
}

fn check_checked_push_veclike_checked_push_only<K, V, C>(mut c: C)
where
    K: Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = K, Value = V> + CheckedPush<K, Output = K> + Get<K> + Len,
{
    assert_eq!(Len::len(&c), 0);

    let k0 = c
        .checked_push(V::from_usize(10))
        .expect("expected checked_push to succeed");
    let k1 = c
        .checked_push(V::from_usize(20))
        .expect("expected checked_push to succeed");
    assert_eq!(c.get(&k0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&k1), Some(&V::from_usize(20)));
    assert_eq!(Len::len(&c), 2);
}

#[cfg(feature = "arrayvec")]
fn check_checked_push_arrayvec_cap<T, const CAP: usize>()
where
    T: FromUsize + Clone + PartialEq + Debug,
{
    use arrayvec::ArrayVec;

    let mut c = ArrayVec::<T, CAP>::new();
    for i in 0..CAP {
        assert_eq!(c.checked_push(T::from_usize(i)), Some(i));
    }
    assert_eq!(c.checked_push(T::from_usize(999)), None);
    assert_eq!(Len::len(&c), CAP);
}

#[cfg(feature = "heapless")]
fn check_checked_push_heapless_cap<T, C, const CAP: usize>(mut c: C)
where
    T: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = T> + CheckedPush<usize, Output = usize> + Len,
{
    for i in 0..CAP {
        assert_eq!(c.checked_push(T::from_usize(i)), Some(i));
    }
    assert_eq!(c.checked_push(T::from_usize(999)), None);
    assert_eq!(Len::len(&c), CAP);
}

#[cfg(feature = "heapless")]
fn check_checked_insert_heapless_linear_map_cap<K, V, const CAP: usize>()
where
    K: FromUsize + Eq + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
{
    use heapless::LinearMap;

    let mut c = LinearMap::<K, V, CAP>::new();
    for i in 0..CAP {
        assert_eq!(
            c.checked_insert(K::from_usize(i), V::from_usize(i)),
            Some(None)
        );
    }
    assert_eq!(
        c.checked_insert(K::from_usize(999), V::from_usize(999)),
        None
    );
    assert_eq!(
        c.checked_insert(K::from_usize(0), V::from_usize(1000)),
        Some(Some(V::from_usize(0)))
    );
    assert_eq!(Len::len(&c), CAP);
}

#[cfg(feature = "heapless")]
fn check_checked_insert_heapless_indexmap_cap<K, V, const CAP: usize>()
where
    K: FromUsize + Eq + std::hash::Hash + Clone + PartialEq + Debug,
    V: FromUsize + Clone + PartialEq + Debug,
{
    use heapless::index_map::FnvIndexMap;

    let mut c = FnvIndexMap::<K, V, CAP>::new();
    for i in 0..CAP {
        assert_eq!(
            c.checked_insert(K::from_usize(i), V::from_usize(i)),
            Some(None)
        );
    }
    assert_eq!(
        c.checked_insert(K::from_usize(999), V::from_usize(999)),
        None
    );
    assert_eq!(
        c.checked_insert(K::from_usize(0), V::from_usize(1000)),
        Some(Some(V::from_usize(0)))
    );
    assert_eq!(Len::len(&c), CAP);
}

#[cfg(feature = "heapless")]
fn check_checked_insert_heapless_index_set_cap<K, const CAP: usize>()
where
    K: FromUsize + Eq + std::hash::Hash + Clone + PartialEq + Debug,
{
    use heapless::index_set::FnvIndexSet;

    let mut c = FnvIndexSet::<K, CAP>::new();
    for i in 0..CAP {
        assert_eq!(c.checked_insert(K::from_usize(i), ()), Some(true));
    }
    assert_eq!(c.checked_insert(K::from_usize(999), ()), None);
    assert_eq!(c.checked_insert(K::from_usize(0), ()), Some(false));
    assert_eq!(Len::len(&c), CAP);
}

#[cfg(feature = "tinyvec")]
fn check_checked_push_tinyvec_arrayvec_cap() {
    use tinyvec::ArrayVec;

    let mut c = ArrayVec::<[i32; 4]>::from_array_empty([0; 4]);
    for i in 0..4 {
        assert_eq!(c.checked_push(i as i32), Some(i));
    }
    assert_eq!(c.checked_push(999), None);
    assert_eq!(Len::len(&c), 4);
}

#[cfg(feature = "arrayvec")]
fn check_checked_push_arraystring_until_full<const CAP: usize>() {
    use arrayvec::ArrayString;

    let mut s = ArrayString::<CAP>::new();

    while s.checked_push('a').is_some() {}

    assert_eq!(s.checked_push('a'), None);
}

fn check_swap_remove_after_three_elements<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V> + Get<usize> + SwapRemove<usize, Output = V> + Len,
{
    assert_eq!(c.swap_remove(&1), V::from_usize(20));
    assert_eq!(Len::len(&c), 2);
    assert_eq!(c.get(&0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&1), Some(&V::from_usize(30)));

    assert_eq!(c.swap_remove(&1), V::from_usize(30));
    assert_eq!(Len::len(&c), 1);
    assert_eq!(c.get(&0), Some(&V::from_usize(10)));
}

fn check_swap_remove<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V>
        + Push<usize, Output = usize>
        + Get<usize>
        + SwapRemove<usize, Output = V>
        + Len,
{
    c.push(V::from_usize(10));
    c.push(V::from_usize(20));
    c.push(V::from_usize(30));

    check_swap_remove_after_three_elements(c);
}

fn check_swap_remove_checked_push<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V>
        + CheckedPush<usize, Output = usize>
        + Get<usize>
        + SwapRemove<usize, Output = V>
        + Len,
{
    for i in [10, 20, 30] {
        c.checked_push(V::from_usize(i))
            .expect("expected checked_push to succeed");
    }

    check_swap_remove_after_three_elements(c);
}

fn check_shift_remove_after_five_elements<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V> + Get<usize> + ShiftRemove<usize, Output = V> + Len,
{
    assert_eq!(c.shift_remove(&1), V::from_usize(20));
    assert_eq!(Len::len(&c), 4);

    assert_eq!(c.get(&0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&1), Some(&V::from_usize(30)));
    assert_eq!(c.get(&2), Some(&V::from_usize(40)));
    assert_eq!(c.get(&3), Some(&V::from_usize(50)));

    assert_eq!(c.shift_remove(&1), V::from_usize(30));
    assert_eq!(Len::len(&c), 3);

    assert_eq!(c.get(&0), Some(&V::from_usize(10)));
    assert_eq!(c.get(&1), Some(&V::from_usize(40)));
    assert_eq!(c.get(&2), Some(&V::from_usize(50)));
}

fn check_shift_remove<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V>
        + CheckedPush<usize, Output = usize>
        + Get<usize>
        + ShiftRemove<usize, Output = V>
        + Len,
{
    c.checked_push(V::from_usize(10)).unwrap();
    c.checked_push(V::from_usize(20)).unwrap();
    c.checked_push(V::from_usize(30)).unwrap();
    c.checked_push(V::from_usize(40)).unwrap();
    c.checked_push(V::from_usize(50)).unwrap();

    check_shift_remove_after_five_elements(c);
}

fn check_shift_remove_checked_push<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V>
        + CheckedPush<usize, Output = usize>
        + Get<usize>
        + ShiftRemove<usize, Output = V>
        + Len,
{
    for i in [10, 20, 30, 40, 50] {
        c.checked_push(V::from_usize(i))
            .expect("expected checked_push to succeed");
    }

    check_shift_remove_after_five_elements(c);
}

fn check_resize<V, C>(mut c: C)
where
    V: FromUsize + Clone + PartialEq + Debug,
    C: Keyed<Key = usize, Value = V> + Get<usize> + Len + Resize,
{
    c.resize(3, V::from_usize(1));
    assert_eq!(Len::len(&c), 3);
    assert_eq!(c.get(&0), Some(&V::from_usize(1)));
    assert_eq!(c.get(&1), Some(&V::from_usize(1)));
    assert_eq!(c.get(&2), Some(&V::from_usize(1)));

    c.resize(5, V::from_usize(7));
    assert_eq!(Len::len(&c), 5);
    assert_eq!(c.get(&3), Some(&V::from_usize(7)));
    assert_eq!(c.get(&4), Some(&V::from_usize(7)));

    c.resize(2, V::from_usize(0));
    assert_eq!(Len::len(&c), 2);
}

fn check_indexed<C>(c: &mut C)
where
    C: ?Sized + Keyed<Key = usize, Value = i32> + Get<usize> + Set<usize> + Modify<usize> + Len,
{
    assert_eq!(Len::len(&*c), 3);

    assert_eq!(c.get(&0), Some(&10));

    c.set(1, 25);
    assert_eq!(c.get(&1), Some(&25));

    c.modify(&2, |v| *v += 5);
    assert_eq!(c.get(&2), Some(&35));
}

fn check_scalar<V>(initial: V, alt1: V, alt2: V, alt3: V)
where
    V: Clone + PartialEq + Debug,
    V: Keyed<Key = usize, Value = V>
        + Get<usize>
        + Set<usize, Output = Option<V>>
        + Modify<usize>
        + PushEvicting<V>
        + Len
        + IntoIter<usize>
        + WithOne<V>
        + Assign,
{
    let mut v = initial.clone();
    assert_eq!(v.get(&0), Some(&initial));
    assert_eq!(v.get(&1), None);
    assert_eq!(Len::len(&v), 1);

    assert_eq!(v.set(0, alt1.clone()), Some(initial.clone()));
    assert_eq!(v.get(&0), Some(&alt1));

    v.modify(&0, |x| *x = alt2.clone());
    assert_eq!(v.get(&0), Some(&alt2));

    assert_eq!(v.push_evicting(alt3.clone()), Some(alt2.clone()));
    assert_eq!(v.get(&0), Some(&alt3));

    assert_eq!(
        IntoIter::into_iter(v.clone()).collect::<Vec<_>>(),
        [(0, alt3.clone())],
    );

    check_with_one::<V, V, V>(alt1.clone(), alt1.clone());
    check_assign(v, alt1);
}

mod scalars_tests {
    use super::*;

    macro_rules! test_scalar {
        ($($t:ty: [$($v:expr),+]),* $(,)?) => {
            $(
                {
                    let [a, b, c, d]: [$t; 4] = [$($v),+];
                    check_scalar(a, b, c, d);
                }
            )*
        };
    }

    #[test]
    fn test_traits() {
        test_scalar! {
            i8: [10i8, 20, 30, 40],
            i16: [10i16, 20, 30, 40],
            i32: [10i32, 20, 30, 40],
            i64: [10i64, 20, 30, 40],
            i128: [10i128, 20, 30, 40],
            isize: [10isize, 20, 30, 40],
            u8: [10u8, 20, 30, 40],
            u16: [10u16, 20, 30, 40],
            u32: [10u32, 20, 30, 40],
            u64: [10u64, 20, 30, 40],
            u128: [10u128, 20, 30, 40],
            usize: [10, 20, 30, 40],
            f32: [1.0f32, 2.0, 3.0, 4.0],
            f64: [1.0f64, 2.0, 3.0, 4.0],
            char: ['a', 'b', 'c', 'd'],
            bool: [false, true, false, true],
            (): [(), (), (), ()],
        };
    }
}

mod one_tests {
    use super::*;
    use maplike::one::One;

    #[test]
    fn test_traits_on_one() {
        let mut c = One::new(10);

        assert_eq!(c.get(&0), Some(&10));
        assert_eq!(c.get(&1), None);

        assert_eq!(c.set(0, 20), Some(10));
        assert_eq!(c.get(&0), Some(&20));

        assert_eq!(c.push_evicting(30), Some(20));
        assert_eq!(c.get(&0), Some(&30));

        check_with_one::<i32, i32, One<i32>>(40, 40);
        check_assign(One::new(1), One::new(2));

        let one = One::new(88);
        assert_eq!(AsRef::<i32>::as_ref(&one), &88);

        let mut one = One::new(1);
        *AsMut::<i32>::as_mut(&mut one) = 9;
        assert_eq!(AsRef::<i32>::as_ref(&one), &9);
    }
}

#[cfg(feature = "alloc")]
mod box_tests {
    use super::*;
    use std::boxed::Box;

    #[test]
    fn test_traits_on_box() {
        let mut c = Box::new(10);

        assert_eq!(c.get(&0), Some(&10));
        assert_eq!(c.get(&1), None);
        assert_eq!(c.len(), 1);

        assert_eq!(c.set(0, 20), Some(10));
        assert_eq!(c.get(&0), Some(&20));

        c.modify(&0, |v| *v = 21);
        assert_eq!(c.get(&0), Some(&21));

        assert_eq!(c.push_evicting(30), Some(21));
        assert_eq!(c.get(&0), Some(&30));

        check_with_one::<i32, i32, Box<i32>>(40, 40);
        check_assign(Box::new(1), Box::new(2));

        assert_eq!(
            IntoIter::into_iter(Box::new(9)).collect::<Vec<_>>(),
            [(0, 9)],
        );
    }
}

#[cfg(feature = "alloc")]
mod rc_tests {
    use super::*;
    use std::rc::{Rc, Weak};

    #[test]
    fn test_traits_on_rc() {
        let mut c = Rc::new(10);

        assert_eq!(c.get(&0), Some(&10));
        assert_eq!(c.get(&1), None);
        assert_eq!(c.len(), 1);

        assert_eq!(c.set(0, 20), Some(10));
        assert_eq!(c.get(&0), Some(&20));

        c.modify(&0, |v| *v = 21);
        assert_eq!(c.get(&0), Some(&21));

        assert_eq!(c.push_evicting(30), Some(21));
        assert_eq!(c.get(&0), Some(&30));

        let c = Rc::with_one(40);
        assert_eq!(c.get(&0), Some(&40));
        assert_eq!(c.len(), 1);
        check_assign(Rc::new(1), Rc::new(2));
    }

    #[test]
    fn test_traits_on_rc_weak() {
        let rc = Rc::new(42);
        let mut weak = Rc::downgrade(&rc);
        assert_eq!(weak.len(), 1);

        assert_eq!(weak.remove(&0), None);
        assert_eq!(weak.len(), 0);

        let rc = Rc::new(42);
        let weak = Rc::downgrade(&rc);
        drop(rc);
        assert_eq!(weak.len(), 0);

        let rc = Rc::new(42);
        let mut weak = Rc::downgrade(&rc);
        weak.clear();
        assert_eq!(weak.len(), 0);

        /*let rc = Rc::new(9);
        let weak = Rc::downgrade(&rc);
        assert_eq!(IntoIter::into_iter(weak).collect::<Vec<_>>(), [(0, 9)],);

        let rc = Rc::new(9);
        let weak = Rc::downgrade(&rc);
        drop(rc);
        assert_eq!(IntoIter::into_iter(weak).collect::<Vec<_>>(), Vec::new());*/

        let mut weak = Weak::<i32>::new();
        let rc = Rc::new(1);
        weak.assign(Rc::downgrade(&rc));
        assert_eq!(weak.len(), 1);
    }
}

#[cfg(feature = "std")]
mod std_tests {
    use super::*;
    use std::collections::hash_map::{Entry as HashMapStdEntry, RandomState};
    use std::collections::{HashMap, HashSet};
    use std::sync::{Arc, Weak};

    fn check_hashmap_entry_variants() {
        let mut map = HashMap::<usize, i32>::new();
        if let HashMapStdEntry::Vacant(v) = map.entry(1) {
            assert_eq!(VacantEntry::key(&v), &1);
        } else {
            panic!("expected vacant entry");
        }

        let mut map = HashMap::<usize, i32>::new();
        if let HashMapStdEntry::Vacant(v) = map.entry(1) {
            assert_eq!(VacantEntry::into_key(v), 1);
        } else {
            panic!("expected vacant entry");
        }

        let mut map = HashMap::<usize, i32>::new();
        if let HashMapStdEntry::Vacant(v) = map.entry(2) {
            assert_eq!(*VacantEntry::insert(v, 20), 20);
        } else {
            panic!("expected vacant entry");
        }
        assert_eq!(map.get(&2), Some(&20));

        let mut map = HashMap::<usize, i32>::new();
        if let HashMapStdEntry::Vacant(v) = map.entry(3) {
            let occupied = VacantEntry::insert_entry(v, 30);
            assert_eq!(OccupiedEntry::get(&occupied), &30);
        } else {
            panic!("expected vacant entry");
        }
        assert_eq!(map.get(&3), Some(&30));

        let mut map = HashMap::<usize, i32>::new();
        map.entry(4).or_insert(40);
        if let HashMapStdEntry::Occupied(o) = map.entry(4) {
            assert_eq!(OccupiedEntry::key(&o), &4);
            assert_eq!(OccupiedEntry::get(&o), &40);
        } else {
            panic!("expected occupied entry");
        }
    }

    #[test]
    fn test_traits_on_hashmap() {
        check_checked_insert_map(HashMap::<usize, i32>::new());
        check_keyed(HashMap::<usize, i32>::new(), Some(20));
        check_modify::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_into_iter::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_borrow_str(HashMap::<String, i32>::new());
        check_entry::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_hashmap_entry_variants();
        check_with_capacity::<HashMap<usize, i32>>();
        check_with_hasher::<_, HashMap<usize, i32>>(RandomState::new());
        check_with_capacity_and_hasher::<_, HashMap<usize, i32>>(RandomState::new());
        check_assign(
            HashMap::from([(1, 1i32)]),
            HashMap::from([(2, 2i32), (3, 3i32)]),
        );
    }

    #[test]
    fn test_traits_on_hashset() {
        check_checked_insert_set(HashSet::<usize>::new());
        check_keyed(HashSet::<usize>::new(), Some(()));
        check_into_iter::<usize, (), HashSet<usize>>(HashSet::new());
        check_with_one::<usize, (), HashSet<usize>>(7, ());
        check_with_capacity::<HashSet<usize>>();
        check_with_hasher::<_, HashSet<usize>>(RandomState::new());
        check_with_capacity_and_hasher::<_, HashSet<usize>>(RandomState::new());
        check_assign(HashSet::from([1]), HashSet::from([2, 3]));
    }

    #[test]
    fn test_traits_on_arc() {
        let mut c = Arc::new(10);

        assert_eq!(c.get(&0), Some(&10));
        assert_eq!(c.get(&1), None);
        assert_eq!(c.len(), 1);

        assert_eq!(c.set(0, 20), Some(10));
        assert_eq!(c.get(&0), Some(&20));

        c.modify(&0, |v| *v = 21);
        assert_eq!(c.get(&0), Some(&21));

        assert_eq!(c.push_evicting(30), Some(21));
        assert_eq!(c.get(&0), Some(&30));

        let c = Arc::with_one(40);
        assert_eq!(c.get(&0), Some(&40));
        assert_eq!(c.len(), 1);
        check_assign(Arc::new(1), Arc::new(2));
    }

    #[test]
    fn test_traits_on_arc_weak() {
        let arc = Arc::new(42);
        let mut weak = Arc::downgrade(&arc);
        assert_eq!(weak.len(), 1);

        assert_eq!(weak.remove(&0), None);
        assert_eq!(weak.len(), 0);

        let arc = Arc::new(42);
        let weak = Arc::downgrade(&arc);
        drop(arc);
        assert_eq!(weak.len(), 0);

        /*let arc = Arc::new(9);
        let weak = Arc::downgrade(&arc);
        assert_eq!(IntoIter::into_iter(weak).collect::<Vec<_>>(), [(0, 9)],);

        let arc = Arc::new(9);
        let weak = Arc::downgrade(&arc);
        drop(arc);
        assert_eq!(IntoIter::into_iter(weak).collect::<Vec<_>>(), Vec::new());*/

        let mut weak = Weak::<i32>::new();
        let arc = Arc::new(1);
        weak.assign(Arc::downgrade(&arc));
        assert_eq!(weak.len(), 1);
    }
}

#[cfg(feature = "alloc")]
mod alloc_tests {
    use super::*;
    use std::collections::btree_map::Entry as BTreeMapStdEntry;
    use std::collections::{BTreeMap, BTreeSet};

    fn check_btreemap_entry_variants() {
        let mut map = BTreeMap::<usize, i32>::new();
        if let BTreeMapStdEntry::Vacant(v) = map.entry(1) {
            assert_eq!(VacantEntry::key(&v), &1);
        } else {
            panic!("expected vacant entry");
        }

        let mut map = BTreeMap::<usize, i32>::new();
        if let BTreeMapStdEntry::Vacant(v) = map.entry(1) {
            assert_eq!(VacantEntry::into_key(v), 1);
        } else {
            panic!("expected vacant entry");
        }

        let mut map = BTreeMap::<usize, i32>::new();
        if let BTreeMapStdEntry::Vacant(v) = map.entry(2) {
            assert_eq!(*VacantEntry::insert(v, 20), 20);
        } else {
            panic!("expected vacant entry");
        }
        assert_eq!(map.get(&2), Some(&20));

        let mut map = BTreeMap::<usize, i32>::new();
        if let BTreeMapStdEntry::Vacant(v) = map.entry(3) {
            let occupied = VacantEntry::insert_entry(v, 30);
            assert_eq!(OccupiedEntry::get(&occupied), &30);
        } else {
            panic!("expected vacant entry");
        }
        assert_eq!(map.get(&3), Some(&30));

        let mut map = BTreeMap::<usize, i32>::new();
        map.entry(4).or_insert(40);
        if let BTreeMapStdEntry::Occupied(o) = map.entry(4) {
            assert_eq!(OccupiedEntry::key(&o), &4);
            assert_eq!(OccupiedEntry::get(&o), &40);
        } else {
            panic!("expected occupied entry");
        }
    }

    #[test]
    fn test_traits_on_btreemap() {
        check_checked_insert_map(BTreeMap::<usize, i32>::new());
        check_keyed(BTreeMap::<usize, i32>::new(), Some(20));
        check_modify::<usize, i32, BTreeMap<usize, i32>>(BTreeMap::new());
        check_into_iter::<usize, i32, BTreeMap<usize, i32>>(BTreeMap::new());
        check_borrow_str(BTreeMap::<String, i32>::new());
        check_entry::<usize, i32, BTreeMap<usize, i32>>(BTreeMap::new());
        check_btreemap_entry_variants();
        check_assign(
            BTreeMap::from([(1, 1i32)]),
            BTreeMap::from([(2, 2i32), (3, 3i32)]),
        );
    }

    #[test]
    fn test_traits_on_btreeset() {
        check_checked_insert_set(BTreeSet::<usize>::new());
        check_keyed(BTreeSet::<usize>::new(), Some(()));
        check_into_iter::<usize, (), BTreeSet<usize>>(BTreeSet::new());
        check_with_one::<usize, (), BTreeSet<usize>>(7, ());
        check_assign(BTreeSet::from([1]), BTreeSet::from([2, 3]));
    }

    #[test]
    fn test_traits_on_vec() {
        check_checked_push_veclike::<usize, i32, Vec<i32>>(Vec::new());
        check_push_put::<usize, i32, Vec<i32>>(Vec::new());
        check_with_one::<i32, i32, Vec<i32>>(30, 30);
        check_with_capacity::<Vec<i32>>();
        check_vec::<i32, Vec<i32>>(Vec::new());
        check_swap_remove::<i32, Vec<i32>>(Vec::new());
        check_shift_remove::<i32, Vec<i32>>(Vec::new());
        check_resize::<i32, Vec<i32>>(Vec::new());
        check_assign(vec![1i32], vec![2i32, 3i32]);

        let mut c: Vec<i32> = Vec::new();
        c.push(10);
        c.push(20);
        c.push(30);
        let items: Vec<(usize, i32)> = IntoIter::into_iter(c).collect();
        assert_eq!(items, vec![(0, 10), (1, 20), (2, 30)]);
    }

    #[test]
    fn test_traits_on_vecdeque() {
        use std::collections::VecDeque;

        check_checked_push_veclike::<usize, i32, VecDeque<i32>>(VecDeque::new());
        check_push_put::<usize, i32, VecDeque<i32>>(VecDeque::new());
        check_with_one::<i32, i32, VecDeque<i32>>(30, 30);
        check_with_capacity::<VecDeque<i32>>();
        check_vec::<i32, VecDeque<i32>>(VecDeque::new());
        check_shift_remove::<i32, VecDeque<i32>>(VecDeque::new());
        check_resize::<i32, VecDeque<i32>>(VecDeque::new());
        check_assign(VecDeque::from([1i32]), VecDeque::from([2i32, 3i32]));

        let mut c: VecDeque<i32> = VecDeque::new();
        c.push(10);
        c.push(20);
        c.push(30);
        let items: Vec<(usize, i32)> = IntoIter::into_iter(c).collect();
        assert_eq!(items, vec![(0, 10), (1, 20), (2, 30)]);
    }

    #[test]
    fn test_traits_on_linkedlist() {
        use std::collections::LinkedList;

        check_checked_push_veclike::<usize, i32, LinkedList<i32>>(LinkedList::new());
        check_push_put::<usize, i32, LinkedList<i32>>(LinkedList::new());
        check_with_one::<i32, i32, LinkedList<i32>>(30, 30);
        check_vec::<i32, LinkedList<i32>>(LinkedList::new());
        check_assign(LinkedList::from([1i32]), LinkedList::from([2i32, 3i32]));

        let mut c: LinkedList<i32> = LinkedList::new();
        c.push(10);
        c.push(20);
        c.push(30);
        let items: Vec<(usize, i32)> = IntoIter::into_iter(c).collect();
        assert_eq!(items, vec![(0, 10), (1, 20), (2, 30)]);
    }

    #[test]
    fn test_traits_on_binary_heap() {
        use maplike::iter::{IntoValues, Values};
        use std::collections::BinaryHeap;

        let heap = BinaryHeap::from([3i32, 1, 2]);
        let mut values: Vec<i32> = Values::values(&heap).copied().collect();
        values.sort();
        assert_eq!(values, vec![1, 2, 3]);

        let heap = BinaryHeap::from([4i32, 5]);
        let mut values: Vec<i32> = IntoValues::into_values(heap).collect();
        values.sort();
        assert_eq!(values, vec![4, 5]);
    }
}

mod array_tests {
    use super::*;

    #[test]
    fn test_traits_on_array() {
        check_indexed(&mut [10i32, 20, 30]);
        check_assign([0i32, 0, 0], [1i32, 2, 3]);
    }
}

mod slice_tests {
    use super::*;

    #[test]
    fn test_traits_on_slice() {
        let mut backing = [10i32, 20, 30];
        check_indexed(&mut backing[..]);
    }
}

mod tuple_tests {
    use super::*;

    #[test]
    fn test_traits_on_tuple() {
        check_assign((0i32, 0i32), (1i32, 2i32));
    }
}

mod option_tests {
    use super::*;

    #[test]
    fn test_traits_on_option() {
        let mut c = None;
        assert_eq!(c.get(&0), None);
        assert_eq!(c.get(&1), None);
        assert_eq!(c.len(), 0);

        assert_eq!(c.push_evicting(i32::from_usize(10)), None);
        assert_eq!(c.get(&0), Some(&i32::from_usize(10)));
        assert_eq!(c.len(), 1);

        assert_eq!(c.set(0, i32::from_usize(11)), Some(i32::from_usize(10)));
        assert_eq!(c.get(&0), Some(&i32::from_usize(11)));

        c.modify(&0, |v| *v = i32::from_usize(12));
        assert_eq!(c.get(&0), Some(&i32::from_usize(12)));

        assert_eq!(
            c.push_evicting(i32::from_usize(13)),
            Some(i32::from_usize(12))
        );
        assert_eq!(
            c.push_evicting(i32::from_usize(14)),
            Some(i32::from_usize(13))
        );
        assert_eq!(c.get(&0), Some(&i32::from_usize(14)));

        assert_eq!(c.remove(&1), None);
        assert_eq!(c.remove(&0), Some(i32::from_usize(14)));
        assert_eq!(c.len(), 0);

        c.clear();
        assert_eq!(c.get(&0), None);

        assert_eq!(Option::<i32>::with_one(5), Some(5));
        assert_eq!(
            IntoIter::into_iter(Option::<i32>::with_one(9)).collect::<Vec<_>>(),
            [(0, 9)],
        );

        check_with_one::<i32, i32, Option<i32>>(30, 30);
    }
}

#[cfg(feature = "stable-vec")]
mod stable_vec_tests {
    use super::*;
    use stable_vec::StableVec;

    #[test]
    fn test_traits_on_stable_vec() {
        let mut v = StableVec::<i32>::new();
        assert_eq!(v.checked_insert(2, 20), Some(None));
        assert_eq!(v.get(2), Some(&20));
        check_checked_push_veclike::<usize, i32, StableVec<i32>>(StableVec::new());
        check_keyed(StableVec::<i32>::new(), Some(20));
        check_modify::<usize, i32, StableVec<i32>>(StableVec::new());
        check_into_iter::<usize, i32, StableVec<i32>>(StableVec::new());
        check_push_put::<usize, i32, StableVec<i32>>(StableVec::new());
        check_with_one::<i32, i32, StableVec<i32>>(30, 30);
        check_with_capacity::<StableVec<i32>>();
        check_pushed_insert_remove::<usize, i32, StableVec<i32>>(StableVec::new());

        let mut a = StableVec::new();
        a.push(1i32);
        let mut b = StableVec::new();
        b.push(2i32);
        b.push(3i32);
        check_assign(a, b);
    }
}

#[cfg(feature = "slab")]
mod slab_tests {
    use super::*;
    use slab::Slab;

    #[test]
    fn test_traits_on_slab() {
        check_checked_push_veclike::<usize, i32, Slab<i32>>(Slab::new());
        check_push_put::<usize, i32, Slab<i32>>(Slab::new());
        check_with_one::<i32, i32, Slab<i32>>(30, 30);
        check_with_capacity::<Slab<i32>>();
        check_push_remove_into_iter::<usize, i32, Slab<i32>>(Slab::new());
        check_assign_no_partial_eq(Slab::<i32>::new(), Slab::new());
    }
}

#[cfg(feature = "slotmap")]
mod slotmap_tests {
    use super::*;
    use slotmap::{DefaultKey, DenseSlotMap, SecondaryMap, SlotMap};

    #[test]
    fn test_traits_on_slotmap() {
        check_checked_push_veclike::<DefaultKey, i32, SlotMap<DefaultKey, i32>>(SlotMap::new());
        check_push_put::<DefaultKey, i32, SlotMap<DefaultKey, i32>>(SlotMap::new());
        check_with_one::<i32, i32, SlotMap<DefaultKey, i32>>(30, 30);
        check_with_capacity::<SlotMap<DefaultKey, i32>>();
        check_push_remove_into_iter::<DefaultKey, i32, SlotMap<DefaultKey, i32>>(SlotMap::new());
        check_assign_no_partial_eq(SlotMap::<DefaultKey, i32>::new(), SlotMap::new());
    }

    #[test]
    fn test_traits_on_dense_slotmap() {
        check_checked_push_veclike::<DefaultKey, i32, DenseSlotMap<DefaultKey, i32>>(
            DenseSlotMap::new(),
        );
        check_push_put::<DefaultKey, i32, DenseSlotMap<DefaultKey, i32>>(DenseSlotMap::new());
        check_with_one::<i32, i32, DenseSlotMap<DefaultKey, i32>>(30, 30);
        check_with_capacity::<DenseSlotMap<DefaultKey, i32>>();
        check_push_remove_into_iter::<DefaultKey, i32, DenseSlotMap<DefaultKey, i32>>(
            DenseSlotMap::new(),
        );
        check_assign_no_partial_eq(DenseSlotMap::<DefaultKey, i32>::new(), DenseSlotMap::new());
    }

    #[test]
    fn test_traits_on_secondary_map() {
        let mut keys: SlotMap<DefaultKey, ()> = SlotMap::new();
        let k0 = keys.insert(());
        let k1 = keys.insert(());
        let k2 = keys.insert(());

        check_checked_insert_map_at_key(SecondaryMap::<DefaultKey, i32>::new(), k0);
        check_with_capacity::<SecondaryMap<DefaultKey, i32>>();
        check_insert_map_with_keys(SecondaryMap::<DefaultKey, i32>::new(), k0, k1, k2);

        let mut x: SecondaryMap<DefaultKey, i32> = SecondaryMap::new();
        Insert::insert(&mut x, k0, 5);
        let mut y: SecondaryMap<DefaultKey, i32> = SecondaryMap::new();
        Insert::insert(&mut y, k1, 7);
        Insert::insert(&mut y, k2, 9);
        check_assign(x, y);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_traits_on_sparse_secondary_map() {
        use slotmap::SparseSecondaryMap;

        let mut keys: SlotMap<DefaultKey, ()> = SlotMap::new();
        let k0 = keys.insert(());
        let k1 = keys.insert(());
        let k2 = keys.insert(());

        check_with_capacity::<SparseSecondaryMap<DefaultKey, i32>>();
        check_with_hasher::<_, SparseSecondaryMap<DefaultKey, i32>>(
            std::collections::hash_map::RandomState::new(),
        );
        check_with_capacity_and_hasher::<_, SparseSecondaryMap<DefaultKey, i32>>(
            std::collections::hash_map::RandomState::new(),
        );
        check_checked_insert_map_at_key(
            SparseSecondaryMap::<DefaultKey, i32, _>::with_hasher(std::hash::BuildHasherDefault::<
                std::hash::DefaultHasher,
            >::default()),
            k0,
        );
        check_insert_map_with_keys(
            SparseSecondaryMap::<DefaultKey, i32, _>::with_hasher(std::hash::BuildHasherDefault::<
                std::hash::DefaultHasher,
            >::default()),
            k0,
            k1,
            k2,
        );
        check_checked_insert_map_at_key(SparseSecondaryMap::<DefaultKey, i32>::new(), k0);
        check_insert_map_with_keys(SparseSecondaryMap::<DefaultKey, i32>::new(), k0, k1, k2);

        let mut x: SparseSecondaryMap<DefaultKey, i32> = SparseSecondaryMap::new();
        Insert::insert(&mut x, k0, 5);
        let mut y: SparseSecondaryMap<DefaultKey, i32> = SparseSecondaryMap::new();
        Insert::insert(&mut y, k1, 7);
        Insert::insert(&mut y, k2, 9);
        check_assign(x, y);
    }
}

#[cfg(feature = "thunderdome")]
mod thunderdome_tests {
    use super::*;
    use thunderdome::Arena;

    #[test]
    fn test_traits_on_arena() {
        let mut arena = Arena::<i32>::new();
        let index = arena.insert(0);
        assert_eq!(arena.checked_insert(index, 10), Some(Some(0)));
        assert_eq!(arena.get(index), Some(&10));
        check_checked_push_veclike::<thunderdome::Index, i32, Arena<i32>>(Arena::new());
        check_push_put::<thunderdome::Index, i32, Arena<i32>>(Arena::new());
        check_with_one::<i32, i32, Arena<i32>>(30, 30);
        check_with_capacity::<Arena<i32>>();
        check_pushed_insert_remove::<thunderdome::Index, i32, Arena<i32>>(Arena::new());
        check_push_remove_into_iter::<thunderdome::Index, i32, Arena<i32>>(Arena::new());
        check_assign_no_partial_eq(Arena::<i32>::new(), Arena::new());
    }
}

#[cfg(feature = "arrayvec")]
mod arrayvec_tests {
    use super::*;
    use arrayvec::{ArrayString, ArrayVec};

    #[test]
    fn test_traits_on_arrayvec() {
        check_checked_push_veclike::<usize, i32, ArrayVec<i32, 8>>(ArrayVec::new());
        check_checked_push_arrayvec_cap::<i32, 4>();
        //check_push_put::<usize, i32, ArrayVec<i32, 8>>(ArrayVec::new());
        check_with_one::<i32, i32, ArrayVec<i32, 8>>(30, 30);
        //check_vec::<i32, ArrayVec<i32, 8>>(ArrayVec::new());
        check_shift_remove::<i32, ArrayVec<i32, 8>>(ArrayVec::new());
        check_assign(
            {
                let mut a = ArrayVec::<i32, 8>::new();
                a.push(1);
                a
            },
            {
                let mut b = ArrayVec::<i32, 8>::new();
                b.push(2);
                b.push(3);
                b
            },
        );
    }

    #[test]
    fn test_traits_on_arraystring() {
        check_checked_push_arraystring_until_full::<8>();

        let mut s: ArrayString<8> = ArrayString::new();
        assert_eq!(CheckedPush::checked_push(&mut s, 'a').unwrap(), 0);
        assert_eq!(CheckedPush::checked_push(&mut s, 'b').unwrap(), 1);
        assert_eq!(Len::len(&s), 2);
        assert_eq!(s.as_str(), "ab");
        assert_eq!(Pop::pop(&mut s), Some('b'));
        assert_eq!(Pop::pop(&mut s), Some('a'));
        assert_eq!(Pop::pop(&mut s), None);

        let one: ArrayString<8> = WithOne::with_one('x');
        assert_eq!(one.as_str(), "x");
        //let items: Vec<(usize, char)> = IntoIter::into_iter(one).collect();
        //assert_eq!(items, [(0, 'x')]);

        Clear::clear(&mut s);
        assert_eq!(Len::len(&s), 0);

        let a = ArrayString::<8>::from("hi").unwrap();
        let b = ArrayString::<8>::from("bye").unwrap();
        check_assign(a, b);
    }
}

#[cfg(feature = "heapless")]
mod heapless_tests {
    use super::*;
    use heapless::index_map::FnvIndexMap;
    use heapless::index_set::FnvIndexSet;
    use heapless::{Deque, LinearMap, Vec};

    #[test]
    fn test_traits_on_heapless_vec() {
        check_checked_push_veclike_checked_push_only::<usize, i32, Vec<i32, 8>>(Vec::new());
        check_checked_push_heapless_cap::<i32, _, 4>(Vec::<i32, 4>::new());
        check_with_one::<i32, i32, Vec<i32, 8>>(30, 30);
        check_shift_remove_checked_push::<i32, Vec<i32, 8>>(Vec::new());
        check_assign(
            {
                let mut a = Vec::<i32, 8>::new();
                assert!(CheckedPush::checked_push(&mut a, 1).is_some());
                a
            },
            {
                let mut b = Vec::<i32, 8>::new();
                assert!(CheckedPush::checked_push(&mut b, 2).is_some());
                assert!(CheckedPush::checked_push(&mut b, 3).is_some());
                b
            },
        );
    }

    #[test]
    fn test_traits_on_heapless_deque() {
        check_checked_push_veclike_checked_push_only::<usize, i32, Deque<i32, 8>>(Deque::new());
        check_checked_push_heapless_cap::<i32, _, 4>(Deque::<i32, 4>::new());
        check_with_one::<i32, i32, Deque<i32, 8>>(30, 30);
        check_swap_remove_checked_push::<i32, Deque<i32, 8>>(Deque::new());
        check_assign(
            {
                let mut a = Deque::<i32, 8>::new();
                assert!(CheckedPush::checked_push(&mut a, 1).is_some());
                a
            },
            {
                let mut b = Deque::<i32, 8>::new();
                assert!(CheckedPush::checked_push(&mut b, 2).is_some());
                assert!(CheckedPush::checked_push(&mut b, 3).is_some());
                b
            },
        );
    }

    #[test]
    fn test_traits_on_heapless_indexmap() {
        check_checked_insert_map(FnvIndexMap::<usize, i32, 8>::new());
        check_checked_insert_heapless_indexmap_cap::<usize, i32, 4>();
        {
            let mut c = FnvIndexMap::<usize, i32, 8>::new();
            assert_eq!(c.checked_insert(1, 10).expect("checked_insert"), None);
            check_modify_at_key(c, 1);
        }
        {
            let mut c = FnvIndexMap::<usize, i32, 8>::new();
            assert!(c.checked_insert(1, 10).is_some());
            assert!(c.checked_insert(2, 20).is_some());
            assert!(c.checked_insert(3, 30).is_some());
            check_into_iter_three_pairs(c);
        }
        check_assign(
            {
                let mut a = FnvIndexMap::<usize, i32, 8>::new();
                assert!(a.checked_insert(1, 1).is_some());
                a
            },
            {
                let mut b = FnvIndexMap::<usize, i32, 8>::new();
                assert!(b.checked_insert(2, 2).is_some());
                assert!(b.checked_insert(3, 3).is_some());
                b
            },
        );
    }

    #[test]
    fn test_traits_on_heapless_index_set() {
        check_checked_insert_set(FnvIndexSet::<usize, 8>::new());
        check_checked_insert_heapless_index_set_cap::<usize, 4>();
        check_assign(
            {
                let mut a = FnvIndexSet::<usize, 8>::new();
                assert!(a.checked_insert(1, ()).is_some());
                a
            },
            {
                let mut b = FnvIndexSet::<usize, 8>::new();
                assert!(b.checked_insert(2, ()).is_some());
                assert!(b.checked_insert(3, ()).is_some());
                b
            },
        );
    }

    #[test]
    fn test_traits_on_heapless_linear_map() {
        check_checked_insert_map(LinearMap::<usize, i32, 8>::new());
        check_checked_insert_heapless_linear_map_cap::<usize, i32, 4>();
        {
            let mut c = LinearMap::<usize, i32, 8>::new();
            assert_eq!(c.checked_insert(1, 10).expect("checked_insert"), None);
            check_modify_at_key(c, 1);
        }
        {
            let mut c = LinearMap::<usize, i32, 8>::new();
            assert!(c.checked_insert(1, 10).is_some());
            assert!(c.checked_insert(2, 20).is_some());
            assert!(c.checked_insert(3, 30).is_some());
            check_into_iter_three_pairs(c);
        }
        check_assign(
            {
                let mut a = LinearMap::<usize, i32, 8>::new();
                assert!(a.checked_insert(1, 1).is_some());
                a
            },
            {
                let mut b = LinearMap::<usize, i32, 8>::new();
                assert!(b.checked_insert(2, 2).is_some());
                assert!(b.checked_insert(3, 3).is_some());
                b
            },
        );
    }
}

#[cfg(feature = "smallvec")]
mod smallvec_tests {
    use super::*;
    use smallvec::SmallVec;

    #[test]
    fn test_traits_on_smallvec() {
        check_checked_push_veclike::<usize, i32, SmallVec<[i32; 8]>>(SmallVec::new());
        check_push_put::<usize, i32, SmallVec<[i32; 8]>>(SmallVec::new());
        check_with_one::<i32, i32, SmallVec<[i32; 8]>>(30, 30);
        check_with_capacity::<SmallVec<[i32; 8]>>();
        check_vec::<i32, SmallVec<[i32; 8]>>(SmallVec::new());
        check_shift_remove::<i32, SmallVec<[i32; 8]>>(SmallVec::new());
        check_resize::<i32, SmallVec<[i32; 8]>>(SmallVec::new());
        check_assign(
            {
                let mut a = SmallVec::<[i32; 8]>::new();
                a.push(1);
                a
            },
            {
                let mut b = SmallVec::<[i32; 8]>::new();
                b.push(2);
                b.push(3);
                b
            },
        );
    }
}

#[cfg(feature = "thin-vec")]
mod thin_vec_tests {
    use super::*;
    use thin_vec::ThinVec;

    #[test]
    fn test_traits_on_thin_vec() {
        check_checked_push_veclike::<usize, i32, ThinVec<i32>>(ThinVec::new());
        check_push_put::<usize, i32, ThinVec<i32>>(ThinVec::new());
        check_with_one::<i32, i32, ThinVec<i32>>(30, 30);
        check_with_capacity::<ThinVec<i32>>();
        check_vec::<i32, ThinVec<i32>>(ThinVec::new());
        check_swap_remove::<i32, ThinVec<i32>>(ThinVec::new());
        check_shift_remove::<i32, ThinVec<i32>>(ThinVec::new());
        check_resize::<i32, ThinVec<i32>>(ThinVec::new());
        check_assign(
            {
                let mut a = ThinVec::<i32>::new();
                a.push(1);
                a
            },
            {
                let mut b = ThinVec::<i32>::new();
                b.push(2);
                b.push(3);
                b
            },
        );
    }
}

#[cfg(feature = "tinyvec")]
mod tinyvec_tests {
    use super::*;
    use tinyvec::{ArrayVec, TinyVec};

    #[test]
    fn test_traits_on_arrayvec() {
        check_checked_push_veclike::<usize, i32, ArrayVec<[i32; 8]>>(ArrayVec::new());
        check_checked_push_tinyvec_arrayvec_cap();
        check_push_put::<usize, i32, ArrayVec<[i32; 8]>>(ArrayVec::new());
        check_with_one::<i32, i32, ArrayVec<[i32; 8]>>(30, 30);
        check_vec::<i32, ArrayVec<[i32; 8]>>(ArrayVec::new());
        check_shift_remove::<i32, ArrayVec<[i32; 8]>>(ArrayVec::new());
        check_resize::<i32, ArrayVec<[i32; 8]>>(ArrayVec::new());
        check_assign(
            ArrayVec::from_array_len([1i32, 0, 0, 0, 0, 0, 0, 0], 1),
            ArrayVec::from_array_len([2i32, 3, 0, 0, 0, 0, 0, 0], 2),
        );
    }

    #[test]
    fn test_traits_on_tinyvec() {
        check_checked_push_veclike::<usize, i32, TinyVec<[i32; 8]>>(TinyVec::new());
        check_push_put::<usize, i32, TinyVec<[i32; 8]>>(TinyVec::new());
        check_with_one::<i32, i32, TinyVec<[i32; 8]>>(30, 30);
        check_with_capacity::<TinyVec<[i32; 8]>>();
        check_vec::<i32, TinyVec<[i32; 8]>>(TinyVec::new());
        check_shift_remove::<i32, TinyVec<[i32; 8]>>(TinyVec::new());
        check_resize::<i32, TinyVec<[i32; 8]>>(TinyVec::new());

        let mut a = TinyVec::<[i32; 8]>::new();
        a.push(1);
        let mut b = TinyVec::<[i32; 8]>::new();
        b.push(2);
        b.push(3);
        check_assign(a, b);
    }
}

#[cfg(feature = "rstar")]
mod rstar_tests {
    use super::*;
    use rstar::RTree;

    #[test]
    fn test_traits_on_rtree() {
        let mut t = RTree::<(i32, i32)>::new();
        assert_eq!(t.checked_insert((1, 2), ()), Some(()));
        check_keyed(RTree::<(i32, i32)>::new(), Some(()));
        check_into_iter::<(i32, i32), (), RTree<(i32, i32)>>(RTree::new());
        check_with_one::<(i32, i32), (), RTree<(i32, i32)>>((3, 4), ());

        let mut r: RTree<(i32, i32)> = RTree::new();
        Insert::insert(&mut r, (1, 0), ());
        let mut s: RTree<(i32, i32)> = RTree::new();
        Insert::insert(&mut s, (2, 0), ());
        r.assign(s);
        assert!(Get::get(&r, &(2, 0)).is_some());
        assert!(Get::get(&r, &(1, 0)).is_none());
    }
}

#[cfg(feature = "hashbrown")]
mod hashbrown_tests {
    use super::*;
    use hashbrown::DefaultHashBuilder;
    use hashbrown::hash_map::Entry as HashMapHbEntry;
    use hashbrown::{HashMap, HashSet};

    fn check_hashmap_entry_variants() {
        let mut map = HashMap::<usize, i32>::new();
        let HashMapHbEntry::Vacant(v) = map.entry(1) else {
            panic!("expected vacant entry");
        };
        assert_eq!(VacantEntry::key(&v), &1);

        let mut map = HashMap::<usize, i32>::new();
        let HashMapHbEntry::Vacant(v) = map.entry(1) else {
            panic!("expected vacant entry");
        };
        assert_eq!(VacantEntry::into_key(v), 1);

        let mut map = HashMap::<usize, i32>::new();
        let HashMapHbEntry::Vacant(v) = map.entry(2) else {
            panic!("expected vacant entry");
        };
        assert_eq!(*VacantEntry::insert(v, 20), 20);
        assert_eq!(map.get(&2), Some(&20));

        let mut map = HashMap::<usize, i32>::new();
        let HashMapHbEntry::Vacant(v) = map.entry(3) else {
            panic!("expected vacant entry");
        };
        let occupied = VacantEntry::insert_entry(v, 30);
        assert_eq!(OccupiedEntry::get(&occupied), &30);
        assert_eq!(map.get(&3), Some(&30));

        let mut map = HashMap::<usize, i32>::new();
        map.entry(4).or_insert(40);
        let HashMapHbEntry::Occupied(o) = map.entry(4) else {
            panic!("expected occupied entry");
        };
        assert_eq!(OccupiedEntry::key(&o), &4);
        assert_eq!(OccupiedEntry::get(&o), &40);
    }

    #[test]
    fn test_traits_on_hashbrown_hashmap() {
        check_checked_insert_map(HashMap::<usize, i32>::new());
        check_keyed(HashMap::<usize, i32>::new(), Some(20));
        check_modify::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_into_iter::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_borrow_str(HashMap::<String, i32>::new());
        check_entry::<usize, i32, HashMap<usize, i32>>(HashMap::new());
        check_hashmap_entry_variants();
        check_with_capacity::<HashMap<usize, i32>>();
        check_with_hasher::<_, HashMap<usize, i32>>(DefaultHashBuilder::default());
        check_with_capacity_and_hasher::<_, HashMap<usize, i32>>(DefaultHashBuilder::default());
        check_assign(
            HashMap::from([(1, 1i32)]),
            HashMap::from([(2, 2i32), (3, 3i32)]),
        );
    }

    #[test]
    fn test_traits_on_hashbrown_hashset() {
        check_checked_insert_set(HashSet::<usize>::new());
        check_keyed(HashSet::<usize>::new(), Some(()));
        check_into_iter::<usize, (), HashSet<usize>>(HashSet::new());
        check_with_one::<usize, (), HashSet<usize>>(7, ());
        check_with_capacity::<HashSet<usize>>();
        check_with_hasher::<_, HashSet<usize>>(DefaultHashBuilder::default());
        check_with_capacity_and_hasher::<_, HashSet<usize>>(DefaultHashBuilder::default());
        check_assign(HashSet::from([1]), HashSet::from([2, 3]));
    }
}

#[cfg(feature = "indexmap")]
mod indexmap_tests {
    use super::*;
    use indexmap::map::Entry as IndexMapStdEntry;
    use indexmap::{IndexMap, IndexSet};
    use std::collections::hash_map::RandomState;

    fn check_indexmap_entry_variants() {
        let mut map = IndexMap::<usize, i32>::new();
        let IndexMapStdEntry::Vacant(v) = map.entry(1) else {
            panic!("expected vacant entry");
        };
        assert_eq!(VacantEntry::key(&v), &1);

        let mut map = IndexMap::<usize, i32>::new();
        let IndexMapStdEntry::Vacant(v) = map.entry(1) else {
            panic!("expected vacant entry");
        };
        assert_eq!(VacantEntry::into_key(v), 1);

        let mut map = IndexMap::<usize, i32>::new();
        let IndexMapStdEntry::Vacant(v) = map.entry(2) else {
            panic!("expected vacant entry");
        };
        assert_eq!(*VacantEntry::insert(v, 20), 20);
        assert_eq!(map.get(&2), Some(&20));

        let mut map = IndexMap::<usize, i32>::new();
        let IndexMapStdEntry::Vacant(v) = map.entry(3) else {
            panic!("expected vacant entry");
        };
        let occupied = VacantEntry::insert_entry(v, 30);
        assert_eq!(OccupiedEntry::get(&occupied), &30);
        assert_eq!(map.get(&3), Some(&30));

        let mut map = IndexMap::<usize, i32>::new();
        map.entry(4).or_insert(40);
        let IndexMapStdEntry::Occupied(o) = map.entry(4) else {
            panic!("expected occupied entry");
        };
        assert_eq!(OccupiedEntry::key(&o), &4);
        assert_eq!(OccupiedEntry::get(&o), &40);
    }

    #[test]
    fn test_traits_on_indexmap() {
        check_checked_insert_map(IndexMap::<usize, i32>::new());
        check_keyed(IndexMap::<usize, i32>::new(), Some(20));
        check_modify::<usize, i32, IndexMap<usize, i32>>(IndexMap::new());
        check_into_iter::<usize, i32, IndexMap<usize, i32>>(IndexMap::new());
        check_borrow_str(IndexMap::<String, i32>::new());
        check_entry::<usize, i32, IndexMap<usize, i32>>(IndexMap::new());
        check_indexmap_entry_variants();
        check_with_capacity::<IndexMap<usize, i32>>();
        check_with_hasher::<_, IndexMap<usize, i32>>(RandomState::new());
        check_with_capacity_and_hasher::<_, IndexMap<usize, i32>>(RandomState::new());
        check_keyed(
            IndexMap::<usize, i32, _>::with_hasher(std::hash::BuildHasherDefault::<
                std::hash::DefaultHasher,
            >::default()),
            Some(20),
        );
        check_assign(
            IndexMap::from([(1, 1i32)]),
            IndexMap::from([(2, 2i32), (3, 3i32)]),
        );
    }

    #[test]
    fn test_traits_on_indexset() {
        check_checked_insert_set(IndexSet::<usize>::new());
        check_keyed(IndexSet::<usize>::new(), Some(()));
        check_into_iter::<usize, (), IndexSet<usize>>(IndexSet::new());
        check_with_one::<usize, (), IndexSet<usize>>(7, ());
        check_with_capacity::<IndexSet<usize>>();
        check_with_hasher::<_, IndexSet<usize>>(RandomState::new());
        check_with_capacity_and_hasher::<_, IndexSet<usize>>(RandomState::new());
        check_keyed(
            IndexSet::<usize, _>::with_hasher(std::hash::BuildHasherDefault::<
                std::hash::DefaultHasher,
            >::default()),
            Some(()),
        );
        check_assign(IndexSet::from([1]), IndexSet::from([2, 3]));
    }
}

#[cfg(feature = "vecmap")]
mod vecmap_tests {
    use super::*;
    use vecmap::{VecMap, VecSet};

    #[test]
    fn test_traits_on_vecmap() {
        check_checked_insert_map(VecMap::<usize, i32>::new());
        check_keyed(VecMap::<usize, i32>::new(), Some(20));
        check_modify::<usize, i32, VecMap<usize, i32>>(VecMap::new());
        check_into_iter::<usize, i32, VecMap<usize, i32>>(VecMap::new());
        check_borrow_str(VecMap::<String, i32>::new());
        check_with_capacity::<VecMap<usize, i32>>();
        check_assign(
            VecMap::from([(1, 1i32)]),
            VecMap::from([(2, 2i32), (3, 3i32)]),
        );
    }

    #[test]
    fn test_traits_on_vecset() {
        check_checked_insert_set(VecSet::<usize>::new());
        check_keyed(VecSet::<usize>::new(), Some(()));
        check_into_iter::<usize, (), VecSet<usize>>(VecSet::new());
        check_with_one::<usize, (), VecSet<usize>>(7, ());
        check_with_capacity::<VecSet<usize>>();
        check_assign(VecSet::from([1]), VecSet::from([2, 3]));
    }
}

#[cfg(feature = "bidimap")]
mod bidimap_tests {
    use super::*;
    #[cfg(feature = "std")]
    use bidimap::BiHashMap;
    use bidimap::{BiBTreeMap, Overwritten};

    fn check_bidirectional_map<C>(mut c: C)
    where
        C: Keyed<Key = String, Value = i32>
            + Get<String>
            + GetByLeft<str>
            + GetByRight<String>
            + Set<String, Output = Overwritten<String, i32>>
            + Insert<String, Output = Overwritten<String, i32>>
            + CheckedInsert<String, Output = Overwritten<String, i32>>
            + RemoveByLeft<str>
            + RemoveByRight<String>
            + Clear
            + Len,
    {
        assert_eq!(Len::len(&c), 0);
        assert_eq!(c.insert("a".to_string(), 1), Overwritten::Neither);
        assert_eq!(c.insert("b".to_string(), 2), Overwritten::Neither);
        assert_eq!(Len::len(&c), 2);

        assert_eq!(
            c.checked_insert("c".to_string(), 3),
            Some(Overwritten::Neither)
        );
        assert_eq!(Len::len(&c), 3);
        assert_eq!(c.get_by_left("c"), Some(&3));

        assert_eq!(c.get(&"a".to_string()), Some(&1));
        assert_eq!(c.get_by_left("a"), Some(&1));
        assert_eq!(c.get_by_right(&2), Some(&"b".to_string()));

        assert_eq!(
            c.set("a".to_string(), 11),
            Overwritten::Left("a".to_string(), 1)
        );
        assert_eq!(c.get_by_left("a"), Some(&11));
        assert_eq!(c.get_by_right(&11), Some(&"a".to_string()));

        assert_eq!(c.remove_by_left("a"), Some(11));
        assert_eq!(Len::len(&c), 2);
        assert_eq!(c.get_by_left("a"), None);

        assert_eq!(c.remove_by_right(&2), Some("b".to_string()));
        assert_eq!(Len::len(&c), 1);
        assert_eq!(c.get_by_left("c"), Some(&3));
        c.clear();
        assert_eq!(c.get_by_left("b"), None);
        assert_eq!(c.get_by_left("c"), None);
    }

    #[test]
    fn test_traits_on_bibtreemap() {
        check_bidirectional_map(BiBTreeMap::<String, i32>::new());
        check_into_iter::<usize, i32, BiBTreeMap<usize, i32>>(BiBTreeMap::new());

        let mut a = BiBTreeMap::new();
        a.insert("a".to_string(), 1i32);
        let mut b = BiBTreeMap::new();
        b.insert("b".to_string(), 2i32);
        check_assign(a, b);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_traits_on_bihashmap() {
        check_bidirectional_map(BiHashMap::<String, i32>::new());
        check_into_iter::<usize, i32, BiHashMap<usize, i32>>(BiHashMap::new());
        check_with_capacity::<BiHashMap<usize, i32>>();
        check_bidirectional_map(BiHashMap::<String, i32, _, _>::with_hashers(
            std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(),
            std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(),
        ));

        let mut a = BiHashMap::new();
        a.insert("a".to_string(), 1i32);
        let mut b = BiHashMap::new();
        b.insert("b".to_string(), 2i32);
        check_assign(a, b);
    }
}

#[cfg(feature = "geo")]
mod geo_tests {
    use super::*;
    use geo_types::{
        Coord, Geometry, GeometryCollection, Line, LineString, MultiLineString, MultiPoint,
        MultiPolygon, Point, Polygon, Rect, Triangle, coord, line_string,
    };

    impl FromUsize for Coord<i32> {
        fn from_usize(u: usize) -> Self {
            Coord { x: u as i32, y: 0 }
        }
    }

    impl FromUsize for Point<i32> {
        fn from_usize(u: usize) -> Self {
            Point::new(u as i32, 0)
        }
    }

    impl FromUsize for LineString<i32> {
        fn from_usize(u: usize) -> Self {
            let x = u as i32;
            line_string![(x: x, y: 0), (x: x + 1, y: 0)]
        }
    }

    impl FromUsize for Polygon<i32> {
        fn from_usize(u: usize) -> Self {
            let x = u as i32;
            Polygon::new(
                line_string![
                    (x: x, y: x),
                    (x: x + 1, y: x),
                    (x: x + 1, y: x + 1),
                    (x: x, y: x),
                ],
                vec![],
            )
        }
    }

    impl FromUsize for Geometry<i32> {
        fn from_usize(u: usize) -> Self {
            Geometry::Point(Point::from_usize(u))
        }
    }

    #[test]
    fn test_traits_on_geo_scalars() {
        check_scalar(
            coord! { x: 1, y: 2 },
            coord! { x: 3, y: 4 },
            coord! { x: 5, y: 6 },
            coord! { x: 7, y: 8 },
        );
        check_scalar(
            Point::new(1, 2),
            Point::new(3, 4),
            Point::new(5, 6),
            Point::new(7, 8),
        );
        check_scalar(
            Line::new(coord! { x: 0, y: 0 }, coord! { x: 1, y: 1 }),
            Line::new(coord! { x: 2, y: 2 }, coord! { x: 3, y: 3 }),
            Line::new(coord! { x: 4, y: 4 }, coord! { x: 5, y: 5 }),
            Line::new(coord! { x: 6, y: 6 }, coord! { x: 7, y: 7 }),
        );
        check_scalar(
            Rect::new(coord! { x: 0, y: 0 }, coord! { x: 1, y: 1 }),
            Rect::new(coord! { x: 2, y: 2 }, coord! { x: 3, y: 3 }),
            Rect::new(coord! { x: 4, y: 4 }, coord! { x: 5, y: 5 }),
            Rect::new(coord! { x: 6, y: 6 }, coord! { x: 7, y: 7 }),
        );
        check_scalar(
            Triangle::new(
                coord! { x: 0, y: 0 },
                coord! { x: 1, y: 0 },
                coord! { x: 0, y: 1 },
            ),
            Triangle::new(
                coord! { x: 2, y: 2 },
                coord! { x: 3, y: 2 },
                coord! { x: 2, y: 3 },
            ),
            Triangle::new(
                coord! { x: 4, y: 4 },
                coord! { x: 5, y: 4 },
                coord! { x: 4, y: 5 },
            ),
            Triangle::new(
                coord! { x: 6, y: 6 },
                coord! { x: 7, y: 6 },
                coord! { x: 6, y: 7 },
            ),
        );

        let poly = |x: i32| {
            Polygon::new(
                line_string![
                    (x: x, y: x),
                    (x: x + 1, y: x),
                    (x: x + 1, y: x + 1),
                    (x: x, y: x),
                ],
                vec![],
            )
        };
        check_scalar(poly(0), poly(2), poly(4), poly(6));
        check_scalar(
            Geometry::Point(Point::new(1, 2)),
            Geometry::Point(Point::new(3, 4)),
            Geometry::Point(Point::new(5, 6)),
            Geometry::Point(Point::new(7, 8)),
        );
    }

    #[test]
    fn test_traits_on_geo_veclike() {
        check_with_one::<Coord<i32>, Coord<i32>, LineString<i32>>(
            coord! { x: 30, y: 0 },
            coord! { x: 30, y: 0 },
        );
        check_checked_push_veclike::<usize, Coord<i32>, LineString<i32>>(LineString::new(vec![]));
        check_vec::<Coord<i32>, LineString<i32>>(LineString::new(vec![]));
        check_resize::<Coord<i32>, LineString<i32>>(LineString::new(vec![]));
        check_assign(
            LineString::new(vec![coord! { x: 1, y: 0 }]),
            LineString::new(vec![coord! { x: 2, y: 0 }, coord! { x: 3, y: 0 }]),
        );

        check_with_one::<Point<i32>, Point<i32>, MultiPoint<i32>>(
            Point::new(30, 0),
            Point::new(30, 0),
        );
        check_checked_push_veclike::<usize, Point<i32>, MultiPoint<i32>>(MultiPoint::new(vec![]));
        check_vec::<Point<i32>, MultiPoint<i32>>(MultiPoint::new(vec![]));
        check_assign(
            MultiPoint::new(vec![Point::new(1, 0)]),
            MultiPoint::new(vec![Point::new(2, 0), Point::new(3, 0)]),
        );

        let ls = |x: i32| line_string![(x: x, y: 0), (x: x + 1, y: 0)];
        check_with_one::<LineString<i32>, LineString<i32>, MultiLineString<i32>>(ls(30), ls(30));
        check_checked_push_veclike::<usize, LineString<i32>, MultiLineString<i32>>(
            MultiLineString::new(vec![]),
        );
        check_vec::<LineString<i32>, MultiLineString<i32>>(MultiLineString::new(vec![]));

        let poly = |x: i32| {
            Polygon::new(
                line_string![
                    (x: x, y: x),
                    (x: x + 1, y: x),
                    (x: x + 1, y: x + 1),
                    (x: x, y: x),
                ],
                vec![],
            )
        };
        check_with_one::<Polygon<i32>, Polygon<i32>, MultiPolygon<i32>>(poly(30), poly(30));
        check_checked_push_veclike::<usize, Polygon<i32>, MultiPolygon<i32>>(MultiPolygon::new(
            vec![],
        ));
        check_vec::<Polygon<i32>, MultiPolygon<i32>>(MultiPolygon::new(vec![]));

        check_with_one::<Geometry<i32>, Geometry<i32>, GeometryCollection<i32>>(
            Geometry::Point(Point::new(30, 0)),
            Geometry::Point(Point::new(30, 0)),
        );
        check_checked_push_veclike::<usize, Geometry<i32>, GeometryCollection<i32>>(
            GeometryCollection::new_from(vec![]),
        );
        check_vec::<Geometry<i32>, GeometryCollection<i32>>(GeometryCollection::new_from(vec![]));
    }
}

// TODO: `set_or_extend` tests
