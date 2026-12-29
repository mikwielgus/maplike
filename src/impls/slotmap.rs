// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use core::hash::BuildHasher;

use slotmap::{DenseSlotMap, Key, SecondaryMap, SlotMap};

#[cfg(feature = "std")]
use slotmap::SparseSecondaryMap;

use crate::abc::{Container, Keyed};
use crate::ctors::{WithCapacity, WithCapacityAndHasher, WithHasher, WithOne};
use crate::iter::{IntoIter, IntoValues, Iter, Values, ValuesFromKeyValuePairs};
use crate::ops::{
    Capacity, CheckedInsert, CheckedPush, Clear, ContainsKey, Get, Insert, Len, Modify, Push, Put,
    Remove, Set, SetOrExpandTo,
};

impl<K: Key, V> Container for SlotMap<K, V> {
    type Value = V;
}

impl<K: Key, V> Keyed for SlotMap<K, V> {
    type Key = K;
}

impl<K: Key, V> WithCapacity for SlotMap<K, V> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        SlotMap::with_capacity_and_key(capacity)
    }
}

impl<K: Key, V> WithOne<V> for SlotMap<K, V> {
    #[inline(always)]
    fn with_one(element: V) -> Self {
        let mut slot_map = SlotMap::with_key();
        SlotMap::insert(&mut slot_map, element);

        slot_map
    }
}

impl<K: Key, V> ContainsKey<K> for SlotMap<K, V> {
    #[inline(always)]
    fn contains_key(&self, key: &K) -> bool {
        SlotMap::contains_key(self, *key)
    }
}

impl<K: Key, V> Get<K> for SlotMap<K, V> {
    #[inline(always)]
    fn get(&self, key: &K) -> Option<&V> {
        SlotMap::get(self, *key)
    }
}

impl<K: Key, V> Set<K> for SlotMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, key: K, value: V) -> Option<V> {
        assert!(self.contains_key(key));
        Some(core::mem::replace(&mut self[key], value))
    }
}

impl<K: Key, V> Modify<K> for SlotMap<K, V> {
    #[inline(always)]
    fn modify<F>(&mut self, key: &K, f: F)
    where
        F: FnOnce(&mut V),
    {
        f(self.get_mut(*key).expect("no value under key"));
    }
}

impl<K: Key, V> Remove<K> for SlotMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, key: &K) -> Option<V> {
        SlotMap::remove(self, *key)
    }
}

impl<K: Key, V> Push<K> for SlotMap<K, V> {
    type Output = K;

    #[inline(always)]
    fn push(&mut self, value: V) -> K {
        SlotMap::insert(self, value)
    }
}

impl<K: Key, V> CheckedPush<K> for SlotMap<K, V> {
    type Output = K;

    #[inline(always)]
    fn checked_push(&mut self, value: V) -> Option<K> {
        Some(Push::push(self, value))
    }
}

impl<K: Key, V> Put<V> for SlotMap<K, V> {
    #[inline(always)]
    fn put(&mut self, value: V) -> Option<V> {
        SlotMap::insert(self, value);

        None
    }
}

impl<K: Key, V> Clear for SlotMap<K, V> {
    #[inline(always)]
    fn clear(&mut self) {
        SlotMap::clear(self);
    }
}

impl<K: Key, V> Len for SlotMap<K, V> {
    #[inline(always)]
    fn len(&self) -> usize {
        SlotMap::len(self)
    }
}

impl<K: Key, V> Capacity for SlotMap<K, V> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        SlotMap::capacity(self)
    }
}

impl<'a, K: Key + 'a, V: 'a> Values<'a> for SlotMap<K, V> {
    type Values = slotmap::basic::Values<'a, K, V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        SlotMap::values(self)
    }
}

impl<K: Key, V> IntoValues for SlotMap<K, V> {
    type IntoValues = ValuesFromKeyValuePairs<slotmap::basic::IntoIter<K, V>>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        ValuesFromKeyValuePairs(IntoIterator::into_iter(self))
    }
}

impl<'a, K: Key + 'a, V: 'a> Iter<'a, K> for SlotMap<K, V> {
    type Iter = slotmap::basic::Iter<'a, K, V>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        SlotMap::iter(self)
    }
}

impl<K: Key, V> IntoIter<K> for SlotMap<K, V> {
    type IntoIter = slotmap::basic::IntoIter<K, V>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self)
    }
}

impl<K: Key, V> Container for DenseSlotMap<K, V> {
    type Value = V;
}

impl<K: Key, V> Keyed for DenseSlotMap<K, V> {
    type Key = K;
}

impl<K: Key, V> WithCapacity for DenseSlotMap<K, V> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        DenseSlotMap::with_capacity_and_key(capacity)
    }
}

impl<K: Key, V> WithOne<V> for DenseSlotMap<K, V> {
    #[inline(always)]
    fn with_one(element: V) -> Self {
        let mut slot_map = DenseSlotMap::with_key();
        DenseSlotMap::insert(&mut slot_map, element);

        slot_map
    }
}

impl<K: Key, V> ContainsKey<K> for DenseSlotMap<K, V> {
    #[inline(always)]
    fn contains_key(&self, key: &K) -> bool {
        DenseSlotMap::contains_key(self, *key)
    }
}

impl<K: Key, V> Get<K> for DenseSlotMap<K, V> {
    #[inline(always)]
    fn get(&self, key: &K) -> Option<&V> {
        DenseSlotMap::get(self, *key)
    }
}

impl<K: Key, V> Set<K> for DenseSlotMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, key: K, value: V) -> Option<V> {
        assert!(self.contains_key(key));
        Some(core::mem::replace(&mut self[key], value))
    }
}

impl<K: Key, V> Modify<K> for DenseSlotMap<K, V> {
    #[inline(always)]
    fn modify<F>(&mut self, key: &K, f: F)
    where
        F: FnOnce(&mut V),
    {
        f(self.get_mut(*key).expect("no value under key"));
    }
}

impl<K: Key, V> Remove<K> for DenseSlotMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, key: &K) -> Option<V> {
        DenseSlotMap::remove(self, *key)
    }
}

impl<K: Key, V> Push<K> for DenseSlotMap<K, V> {
    type Output = K;

    #[inline(always)]
    fn push(&mut self, value: V) -> K {
        DenseSlotMap::insert(self, value)
    }
}

impl<K: Key, V> CheckedPush<K> for DenseSlotMap<K, V> {
    type Output = K;

    #[inline(always)]
    fn checked_push(&mut self, value: V) -> Option<K> {
        Some(Push::push(self, value))
    }
}

impl<K: Key, V> Put<V> for DenseSlotMap<K, V> {
    #[inline(always)]
    fn put(&mut self, value: V) -> Option<V> {
        DenseSlotMap::insert(self, value);

        None
    }
}

impl<K: Key, V> Clear for DenseSlotMap<K, V> {
    #[inline(always)]
    fn clear(&mut self) {
        DenseSlotMap::clear(self);
    }
}

impl<K: Key, V> Len for DenseSlotMap<K, V> {
    #[inline(always)]
    fn len(&self) -> usize {
        DenseSlotMap::len(self)
    }
}

impl<K: Key, V> Capacity for DenseSlotMap<K, V> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        DenseSlotMap::capacity(self)
    }
}

impl<'a, K: Key + 'a, V: 'a> Values<'a> for DenseSlotMap<K, V> {
    type Values = slotmap::dense::Values<'a, K, V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        DenseSlotMap::values(self)
    }
}

impl<K: Key, V> IntoValues for DenseSlotMap<K, V> {
    type IntoValues = ValuesFromKeyValuePairs<slotmap::dense::IntoIter<K, V>>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        ValuesFromKeyValuePairs(IntoIterator::into_iter(self))
    }
}

impl<'a, K: Key + 'a, V: 'a> Iter<'a, K> for DenseSlotMap<K, V> {
    type Iter = slotmap::dense::Iter<'a, K, V>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        DenseSlotMap::iter(self)
    }
}

impl<K: Key, V> IntoIter<K> for DenseSlotMap<K, V> {
    type IntoIter = slotmap::dense::IntoIter<K, V>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self)
    }
}

impl<K: Key, V> Container for SecondaryMap<K, V> {
    type Value = V;
}

impl<K: Key, V> Keyed for SecondaryMap<K, V> {
    type Key = K;
}

impl<K: Key, V> WithCapacity for SecondaryMap<K, V> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        SecondaryMap::with_capacity(capacity)
    }
}

impl<K: Key, V> ContainsKey<K> for SecondaryMap<K, V> {
    #[inline(always)]
    fn contains_key(&self, key: &K) -> bool {
        SecondaryMap::contains_key(self, *key)
    }
}

impl<K: Key, V> Get<K> for SecondaryMap<K, V> {
    #[inline(always)]
    fn get(&self, key: &K) -> Option<&V> {
        SecondaryMap::get(self, *key)
    }
}

impl<K: Key, V> Set<K> for SecondaryMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, key: K, value: V) -> Option<V> {
        assert!(self.contains_key(key));
        SecondaryMap::insert(self, key, value)
    }
}

impl<K: Key, V> SetOrExpandTo<K> for SecondaryMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, key: K, value: V) -> Option<V> {
        SecondaryMap::insert(self, key, value)
    }
}

impl<K: Key, V> Modify<K> for SecondaryMap<K, V> {
    #[inline(always)]
    fn modify<F>(&mut self, key: &K, f: F)
    where
        F: FnOnce(&mut V),
    {
        f(self.get_mut(*key).expect("no value under key"));
    }
}

impl<K: Key, V> Insert<K> for SecondaryMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        SecondaryMap::insert(self, key, value)
    }
}

impl<K: Key, V> CheckedInsert<K> for SecondaryMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn checked_insert(&mut self, key: K, value: V) -> Option<Self::Output> {
        Some(SecondaryMap::insert(self, key, value))
    }
}

impl<K: Key, V> Remove<K> for SecondaryMap<K, V> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, key: &K) -> Option<V> {
        SecondaryMap::remove(self, *key)
    }
}

impl<K: Key, V> Clear for SecondaryMap<K, V> {
    #[inline(always)]
    fn clear(&mut self) {
        SecondaryMap::clear(self);
    }
}

impl<K: Key, V> Len for SecondaryMap<K, V> {
    #[inline(always)]
    fn len(&self) -> usize {
        SecondaryMap::len(self)
    }
}

impl<K: Key, V> Capacity for SecondaryMap<K, V> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        SecondaryMap::capacity(self)
    }
}

impl<'a, K: Key + 'a, V: 'a> Values<'a> for SecondaryMap<K, V> {
    type Values = slotmap::secondary::Values<'a, K, V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        SecondaryMap::values(self)
    }
}

impl<K: Key, V> IntoValues for SecondaryMap<K, V> {
    type IntoValues = ValuesFromKeyValuePairs<slotmap::secondary::IntoIter<K, V>>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        ValuesFromKeyValuePairs(IntoIterator::into_iter(self))
    }
}

impl<'a, K: Key + 'a, V: 'a> Iter<'a, K> for SecondaryMap<K, V> {
    type Iter = slotmap::secondary::Iter<'a, K, V>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        SecondaryMap::iter(self)
    }
}

impl<K: Key, V> IntoIter<K> for SecondaryMap<K, V> {
    type IntoIter = slotmap::secondary::IntoIter<K, V>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Container for SparseSecondaryMap<K, V, S> {
    type Value = V;
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Keyed for SparseSecondaryMap<K, V, S> {
    type Key = K;
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher + Default> WithCapacity for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        SparseSecondaryMap::with_capacity_and_hasher(capacity, S::default())
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> WithHasher<S> for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn with_hasher(hasher: S) -> Self {
        SparseSecondaryMap::with_hasher(hasher)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> WithCapacityAndHasher<S> for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self {
        SparseSecondaryMap::with_capacity_and_hasher(capacity, hasher)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> ContainsKey<K> for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn contains_key(&self, key: &K) -> bool {
        SparseSecondaryMap::contains_key(self, *key)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Get<K> for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn get(&self, key: &K) -> Option<&V> {
        SparseSecondaryMap::get(self, *key)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Set<K> for SparseSecondaryMap<K, V, S> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, key: K, value: V) -> Option<V> {
        assert!(self.contains_key(key));
        SparseSecondaryMap::insert(self, key, value)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> SetOrExpandTo<K> for SparseSecondaryMap<K, V, S> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, key: K, value: V) -> Option<V> {
        SparseSecondaryMap::insert(self, key, value)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Modify<K> for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn modify<F>(&mut self, key: &K, f: F)
    where
        F: FnOnce(&mut V),
    {
        f(self.get_mut(*key).expect("no value under key"));
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Insert<K> for SparseSecondaryMap<K, V, S> {
    type Output = Option<V>;

    #[inline(always)]
    fn insert(&mut self, key: K, value: V) -> Option<V> {
        SparseSecondaryMap::insert(self, key, value)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> CheckedInsert<K> for SparseSecondaryMap<K, V, S> {
    type Output = Option<V>;

    #[inline(always)]
    fn checked_insert(&mut self, key: K, value: V) -> Option<Self::Output> {
        Some(SparseSecondaryMap::insert(self, key, value))
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Remove<K> for SparseSecondaryMap<K, V, S> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, key: &K) -> Option<V> {
        SparseSecondaryMap::remove(self, *key)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Clear for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn clear(&mut self) {
        SparseSecondaryMap::clear(self);
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Len for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn len(&self) -> usize {
        SparseSecondaryMap::len(self)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> Capacity for SparseSecondaryMap<K, V, S> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        SparseSecondaryMap::capacity(self)
    }
}

#[cfg(feature = "std")]
impl<'a, K: Key + 'a, V: 'a, S: BuildHasher + 'a> Values<'a> for SparseSecondaryMap<K, V, S> {
    type Values = slotmap::sparse_secondary::Values<'a, K, V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        SparseSecondaryMap::values(self)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> IntoValues for SparseSecondaryMap<K, V, S> {
    type IntoValues = ValuesFromKeyValuePairs<slotmap::sparse_secondary::IntoIter<K, V>>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        ValuesFromKeyValuePairs(IntoIterator::into_iter(self))
    }
}

#[cfg(feature = "std")]
impl<'a, K: Key + 'a, V: 'a, S: BuildHasher + 'a> Iter<'a, K> for SparseSecondaryMap<K, V, S> {
    type Iter = slotmap::sparse_secondary::Iter<'a, K, V>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        SparseSecondaryMap::iter(self)
    }
}

#[cfg(feature = "std")]
impl<K: Key, V, S: BuildHasher> IntoIter<K> for SparseSecondaryMap<K, V, S> {
    type IntoIter = slotmap::sparse_secondary::IntoIter<K, V>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self)
    }
}
