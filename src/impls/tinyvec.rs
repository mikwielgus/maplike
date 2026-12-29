// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use tinyvec::{Array, ArrayVec, TinyVec};

use crate::abc::{Container, Keyed};
use crate::ctors::{WithCapacity, WithOne};
use crate::iter::{IntoIter, IntoValues, Iter, Values};
use crate::ops::{
    Capacity, CheckedPush, Clear, ContainsKey, Get, Len, Modify, Pop, Push, Put, Resize, Set,
    SetOrExpandTo, ShiftRemove,
};

impl<A: Array> Container for ArrayVec<A> {
    type Value = A::Item;
}

impl<A: Array> Keyed for ArrayVec<A> {
    type Key = usize;
}

impl<A: Array> WithOne<A::Item> for ArrayVec<A> {
    #[inline(always)]
    fn with_one(element: A::Item) -> Self {
        let mut array_vec = ArrayVec::new();
        ArrayVec::push(&mut array_vec, element);

        array_vec
    }
}

impl<A: Array> ContainsKey<usize> for ArrayVec<A> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index < self.len()
    }
}

impl<A: Array> Get<usize> for ArrayVec<A> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&A::Item> {
        self.as_slice().get(*index)
    }
}

impl<A: Array> Set<usize> for ArrayVec<A> {
    type Output = ();

    #[inline(always)]
    fn set(&mut self, index: usize, value: A::Item) {
        self[index] = value;
    }
}

impl<A: Array> SetOrExpandTo<usize> for ArrayVec<A>
where
    A::Item: Clone,
{
    type Output = Option<A::Item>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: A::Item) -> Option<A::Item> {
        if index < Len::len(self) {
            Some(core::mem::replace(&mut self[index], value))
        } else {
            Resize::resize(self, index + 1, value);

            None
        }
    }
}

impl<A: Array> Modify<usize> for ArrayVec<A> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut A::Item),
    {
        f(&mut self[*index]);
    }
}

impl<A: Array> Push<usize> for ArrayVec<A> {
    type Output = usize;

    #[inline(always)]
    fn push(&mut self, value: A::Item) -> usize {
        ArrayVec::push(self, value);

        self.len() - 1
    }
}

impl<A: Array> CheckedPush<usize> for ArrayVec<A> {
    type Output = usize;

    #[inline(always)]
    fn checked_push(&mut self, value: A::Item) -> Option<usize> {
        let index = self.len();
        if ArrayVec::try_push(self, value).is_none() {
            Some(index)
        } else {
            None
        }
    }
}

impl<A: Array> Pop for ArrayVec<A> {
    #[inline(always)]
    fn pop(&mut self) -> Option<A::Item> {
        ArrayVec::pop(self)
    }
}

impl<A: Array> ShiftRemove<usize> for ArrayVec<A> {
    type Output = A::Item;

    #[inline(always)]
    fn shift_remove(&mut self, key: &usize) -> A::Item {
        ArrayVec::remove(self, *key)
    }
}

impl<A: Array> Put<A::Item> for ArrayVec<A> {
    #[inline(always)]
    fn put(&mut self, value: A::Item) -> Option<A::Item> {
        ArrayVec::push(self, value);

        None
    }
}

impl<A: Array> Clear for ArrayVec<A> {
    #[inline(always)]
    fn clear(&mut self) {
        ArrayVec::clear(self);
    }
}

impl<A: Array> Len for ArrayVec<A> {
    #[inline(always)]
    fn len(&self) -> usize {
        ArrayVec::len(self)
    }
}

impl<A: Array> Capacity for ArrayVec<A> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        ArrayVec::capacity(self)
    }
}

impl<A: Array> Resize for ArrayVec<A> {
    #[inline(always)]
    fn resize(&mut self, new_len: usize, value: A::Item)
    where
        A::Item: Clone,
    {
        ArrayVec::resize(self, new_len, value);
    }
}

impl<'a, A: Array + 'a> Values<'a> for ArrayVec<A>
where
    A::Item: 'a,
{
    type Values = core::slice::Iter<'a, A::Item>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        self.as_slice().iter()
    }
}

impl<A: Array> IntoValues for ArrayVec<A> {
    type IntoValues = <ArrayVec<A> as IntoIterator>::IntoIter;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        IntoIterator::into_iter(self)
    }
}

impl<'a, A: Array + 'a> Iter<'a, usize> for ArrayVec<A>
where
    A::Item: 'a,
{
    type Iter = core::iter::Enumerate<core::slice::Iter<'a, A::Item>>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        self.as_slice().iter().enumerate()
    }
}

impl<A: Array> IntoIter<usize> for ArrayVec<A> {
    type IntoIter = core::iter::Enumerate<<ArrayVec<A> as IntoIterator>::IntoIter>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self).enumerate()
    }
}

impl<A: Array> Container for TinyVec<A> {
    type Value = A::Item;
}

impl<A: Array> Keyed for TinyVec<A> {
    type Key = usize;
}

impl<A: Array> WithCapacity for TinyVec<A> {
    #[inline(always)]
    fn with_capacity(capacity: usize) -> Self {
        TinyVec::with_capacity(capacity)
    }
}

impl<A: Array> WithOne<A::Item> for TinyVec<A> {
    #[inline(always)]
    fn with_one(element: A::Item) -> Self {
        let mut tiny_vec = TinyVec::new();
        TinyVec::push(&mut tiny_vec, element);

        tiny_vec
    }
}

impl<A: Array> ContainsKey<usize> for TinyVec<A> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index < self.len()
    }
}

impl<A: Array> Get<usize> for TinyVec<A> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&A::Item> {
        self.as_slice().get(*index)
    }
}

impl<A: Array> Set<usize> for TinyVec<A> {
    type Output = ();

    #[inline(always)]
    fn set(&mut self, index: usize, value: A::Item) {
        self[index] = value;
    }
}

impl<A: Array> SetOrExpandTo<usize> for TinyVec<A>
where
    A::Item: Clone,
{
    type Output = Option<A::Item>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: A::Item) -> Option<A::Item> {
        if index < Len::len(self) {
            Some(core::mem::replace(&mut self[index], value))
        } else {
            Resize::resize(self, index + 1, value);

            None
        }
    }
}

impl<A: Array> Modify<usize> for TinyVec<A> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut A::Item),
    {
        f(&mut self[*index]);
    }
}

impl<A: Array> Push<usize> for TinyVec<A> {
    type Output = usize;

    #[inline(always)]
    fn push(&mut self, value: A::Item) -> usize {
        TinyVec::push(self, value);

        self.len() - 1
    }
}

impl<A: Array> CheckedPush<usize> for TinyVec<A> {
    type Output = usize;

    #[inline(always)]
    fn checked_push(&mut self, value: A::Item) -> Option<usize> {
        Some(Push::push(self, value))
    }
}

impl<A: Array> Pop for TinyVec<A> {
    #[inline(always)]
    fn pop(&mut self) -> Option<A::Item> {
        TinyVec::pop(self)
    }
}

impl<A: Array> ShiftRemove<usize> for TinyVec<A> {
    type Output = A::Item;

    #[inline(always)]
    fn shift_remove(&mut self, key: &usize) -> A::Item {
        TinyVec::remove(self, *key)
    }
}

impl<A: Array> Put<A::Item> for TinyVec<A> {
    #[inline(always)]
    fn put(&mut self, value: A::Item) -> Option<A::Item> {
        TinyVec::push(self, value);

        None
    }
}

impl<A: Array> Clear for TinyVec<A> {
    #[inline(always)]
    fn clear(&mut self) {
        TinyVec::clear(self);
    }
}

impl<A: Array> Len for TinyVec<A> {
    #[inline(always)]
    fn len(&self) -> usize {
        TinyVec::len(self)
    }
}

impl<A: Array> Capacity for TinyVec<A> {
    #[inline(always)]
    fn capacity(&self) -> usize {
        TinyVec::capacity(self)
    }
}

impl<A: Array> Resize for TinyVec<A> {
    #[inline(always)]
    fn resize(&mut self, new_len: usize, value: A::Item)
    where
        A::Item: Clone,
    {
        TinyVec::resize(self, new_len, value);
    }
}

impl<'a, A: Array + 'a> Values<'a> for TinyVec<A>
where
    A::Item: 'a,
{
    type Values = core::slice::Iter<'a, A::Item>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        self.as_slice().iter()
    }
}

impl<A: Array> IntoValues for TinyVec<A> {
    type IntoValues = <TinyVec<A> as IntoIterator>::IntoIter;

    #[inline(always)]
    fn into_values(self) -> Self::IntoValues {
        IntoIterator::into_iter(self)
    }
}

impl<'a, A: Array + 'a> Iter<'a, usize> for TinyVec<A>
where
    A::Item: 'a,
{
    type Iter = core::iter::Enumerate<core::slice::Iter<'a, A::Item>>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        self.as_slice().iter().enumerate()
    }
}

impl<A: Array> IntoIter<usize> for TinyVec<A> {
    type IntoIter = core::iter::Enumerate<<TinyVec<A> as IntoIterator>::IntoIter>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(self).enumerate()
    }
}
