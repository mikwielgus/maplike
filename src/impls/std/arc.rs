// SPDX-FileCopyrightText: 2026 maplike contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use std_::sync::{Arc, Weak};

use crate::abc::{Container, Keyed};
use crate::ctors::WithOne;
use crate::iter::{Iter, Values};
use crate::ops::{Clear, ContainsKey, Get, Len, Modify, PushEvicting, Remove, Set, SetOrExpandTo};

impl<V> Container for Arc<V> {
    type Value = V;
}

impl<V> Keyed for Arc<V> {
    type Key = usize;
}

impl<V> WithOne<V> for Arc<V> {
    #[inline(always)]
    fn with_one(value: V) -> Self {
        Arc::new(value)
    }
}

impl<V> ContainsKey<usize> for Arc<V> {
    #[inline(always)]
    fn contains_key(&self, index: &usize) -> bool {
        *index == 0
    }
}

impl<V> Get<usize> for Arc<V> {
    #[inline(always)]
    fn get(&self, index: &usize) -> Option<&V> {
        if *index == 0 { Some(&**self) } else { None }
    }
}

impl<V> Set<usize> for Arc<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set(&mut self, index: usize, value: V) -> Option<V> {
        assert_eq!(index, 0);
        Some(core::mem::replace(
            Arc::get_mut(self).expect("Arc is not uniquely owned"),
            value,
        ))
    }
}

impl<V> SetOrExpandTo<usize> for Arc<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn set_or_expand_to(&mut self, index: usize, value: V) -> Option<V> {
        Set::set(self, index, value)
    }
}

impl<V> Modify<usize> for Arc<V> {
    #[inline(always)]
    fn modify<F>(&mut self, index: &usize, f: F)
    where
        F: FnOnce(&mut V),
    {
        assert_eq!(*index, 0);
        f(Arc::get_mut(self).expect("Arc is not uniquely owned"))
    }
}

impl<V> PushEvicting<V> for Arc<V> {
    #[inline(always)]
    fn push_evicting(&mut self, value: V) -> Option<V> {
        Some(core::mem::replace(
            Arc::get_mut(self).expect("Arc is not uniquely owned"),
            value,
        ))
    }
}

impl<V> Len for Arc<V> {
    #[inline(always)]
    fn len(&self) -> usize {
        1
    }
}

impl<'a, V: 'a> Values<'a> for Arc<V> {
    type Values = core::iter::Once<&'a V>;

    #[inline(always)]
    fn values(&'a self) -> Self::Values {
        core::iter::once(self.as_ref())
    }
}

impl<'a, V: 'a> Iter<'a, usize> for Arc<V> {
    type Iter = core::iter::Once<(usize, &'a V)>;

    #[inline(always)]
    fn iter(&'a self) -> Self::Iter {
        core::iter::once((0, self.as_ref()))
    }
}

impl<V> Container for Weak<V> {
    type Value = V;
}

impl<V> Keyed for Weak<V> {
    type Key = usize;
}

impl<V> Remove<usize> for Weak<V> {
    type Output = Option<V>;

    #[inline(always)]
    fn remove(&mut self, index: &usize) -> Option<V> {
        if *index == 0 {
            *self = Weak::new();
            None
        } else {
            None
        }
    }
}

impl<V> Clear for Weak<V> {
    #[inline(always)]
    fn clear(&mut self) {
        *self = Weak::new();
    }
}

impl<V> Len for Weak<V> {
    #[inline(always)]
    fn len(&self) -> usize {
        usize::from(self.upgrade().is_some())
    }
}
