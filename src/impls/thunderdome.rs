// SPDX-FileCopyrightText: 2025 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use thunderdome::{Arena, Index};

use crate::abc::{Container, Keyed};
use crate::ctors::{WithCapacity, WithOne};
use crate::iter::{IntoIter, IntoValues, Iter, Values, ValuesFromKeyValuePairs};
use crate::ops::{
    Capacity, CheckedInsert, CheckedPush, Clear, ContainsKey, Get, Insert, Len, Modify, Push, Put,
    Remove, Set, SetOrExpandTo,
};

impl<V> Container for Arena<V> {
    type Value = V;
}

impl<V> Keyed for Arena<V> {
    type Key = Index;
}

impl<V> WithCapacity for Arena<V> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        Arena::with_capacity(capacity)
    }
}

impl<V> WithOne<V> for Arena<V> {
    #[inline(always)]
    fn with_one(element: V) -> Self {
        let mut arena = Arena::new();
        Arena::insert(&mut arena, element);

        arena
    }
}

impl<V> ContainsKey<Index> for Arena<V> {
    #[inline(always)]
    fn contains_key(&self, key: &Index) -> bool {
        Arena::contains(self, *key)
    }
}

impl<V> Get<Index> for Arena<V> {
    #[inline(always)]
    fn get(&self, key: &Index) -> Option<&V> {
        Arena::get(self, *key)
    }
}

impl<V> Set<Index> for Arena<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, key: Index, value: V) -> Option<V> {
        assert!(self.contains(key));
        Arena::insert_at(self, key, value)
    }
}

impl<V> SetOrExpandTo<Index> for Arena<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, key: Index, value: V) -> Option<V> {
        Insert::insert(self, key, value)
    }
}

impl<V> Modify<Index> for Arena<V> {
    #[inline(always)]
    fn modify<F>(&mut self, key: &Index, f: F)
    where
        F: FnOnce(&mut V),
    {
        f(self.get_mut(*key).expect("no value under key"));
    }
}

impl<V> Insert<Index> for Arena<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn insert(&mut self, key: Index, value: V) -> Option<V> {
        Arena::insert_at(self, key, value)
    }
}

impl<V> CheckedInsert<Index> for Arena<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn checked_insert(&mut self, key: Index, value: V) -> Option<Self::Output> {
        Some(Arena::insert_at(self, key, value))
    }
}

impl<V> Remove<Index> for Arena<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, key: &Index) -> Option<V> {
        Arena::remove(self, *key)
    }
}

impl<V> Push<Index> for Arena<V> {
    type Output = Index;

    #[inline(always)]
    fn push(&mut self, value: V) -> Index {
        Arena::insert(self, value)
    }
}

impl<V> CheckedPush<Index> for Arena<V> {
    type Output = Index;

    #[inline(always)]
    fn checked_push(&mut self, value: V) -> Option<Index> {
        Some(Push::push(self, value))
    }
}

impl<V> Put<V> for Arena<V> {
    #[inline(always)]
    fn put(&mut self, value: V) -> Option<V> {
        Arena::insert(self, value);

        None
    }
}

impl<V> Clear for Arena<V> {
    #[inline(always)]
    fn clear(&mut self) {
        Arena::clear(self);
    }
}

impl<V> Len for Arena<V> {
    #[inline(always)]
    fn len(&self) -> usize {
        Arena::len(self)
    }
}

impl<V> Capacity for Arena<V> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        Arena::capacity(self)
    }
}

impl<'a, V: 'a> Values<'a> for Arena<V> {
    type Values = ValuesFromKeyValuePairs<thunderdome::iter::Iter<'a, V>>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        ValuesFromKeyValuePairs(Arena::iter(self))
    }
}

impl<V> IntoValues for Arena<V> {
    type IntoValues = ValuesFromKeyValuePairs<thunderdome::iter::IntoIter<V>>;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        ValuesFromKeyValuePairs(IntoIterator::into_iter(self))
    }
}

impl<'a, V: 'a> Iter<'a, Index> for Arena<V> {
    type Iter = thunderdome::iter::Iter<'a, V>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        Arena::iter(self)
    }
}

impl<V> IntoIter<Index> for Arena<V> {
    type IntoIter = thunderdome::iter::IntoIter<V>;

    #[inline(always)]
    fn into_iter(self) -> thunderdome::iter::IntoIter<V> {
        IntoIterator::into_iter(self)
    }
}
