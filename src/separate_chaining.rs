use crate::hasher::{hash_key, next_power_of_two};

#[derive(Debug, Clone)]
pub struct Stats {
    pub collisions: usize,
    pub avg_chain_len: f64,
    pub max_chain_len: usize,
    pub load_factor: f64,
    pub resize_count: usize,
}

pub struct SeparateChaining {
    buckets: Vec<Vec<(i64, i64)>>,
    len: usize,
    capacity: usize,
    insert_ops: usize,
    collision_count: usize,
    resize_count: usize,
}

impl SeparateChaining {
    pub fn new(initial_capacity: usize) -> Self {
        let cap = if initial_capacity == 0 {
            1
        } else {
            next_power_of_two(initial_capacity)
        };
        Self {
            buckets: vec![Vec::new(); cap],
            len: 0,
            capacity: cap,
            insert_ops: 0,
            collision_count: 0,
            resize_count: 0,
        }
    }

    pub fn insert(&mut self, key: i64, val: i64) {
        if self.capacity > 0 && self.load_factor() > 0.75 {
            self.resize();
        }

        self.insert_ops += 1;
        let idx = hash_key(key, self.capacity);
        let bucket = &mut self.buckets[idx];

        for (k, v) in bucket.iter_mut() {
            if *k == key {
                *v = val;
                return;
            }
        }

        if !bucket.is_empty() {
            self.collision_count += 1;
        }
        bucket.push((key, val));
        self.len += 1;
    }

    pub fn get(&self, key: i64) -> Option<i64> {
        if self.capacity == 0 {
            return None;
        }
        let idx = hash_key(key, self.capacity);
        self.buckets[idx]
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
    }

    pub fn remove(&mut self, key: i64) -> bool {
        if self.capacity == 0 {
            return false;
        }
        let idx = hash_key(key, self.capacity);
        let bucket = &mut self.buckets[idx];
        if let Some(pos) = bucket.iter().position(|(k, _)| *k == key) {
            bucket.swap_remove(pos);
            self.len -= 1;
            true
        } else {
            false
        }
    }

    pub fn contains_key(&self, key: i64) -> bool {
        self.get(key).is_some()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn load_factor(&self) -> f64 {
        if self.capacity == 0 {
            return 0.0;
        }
        self.len as f64 / self.capacity as f64
    }

    pub fn collision_count(&self) -> usize {
        self.collision_count
    }

    pub fn avg_chain_len(&self) -> f64 {
        let non_empty = self.buckets.iter().filter(|b| !b.is_empty()).count();
        if non_empty == 0 {
            return 0.0;
        }
        self.len as f64 / non_empty as f64
    }

    pub fn max_chain_len(&self) -> usize {
        self.buckets.iter().map(|b| b.len()).max().unwrap_or(0)
    }

    pub fn resize_count(&self) -> usize {
        self.resize_count
    }

    pub fn stats(&self) -> Stats {
        Stats {
            collisions: self.collision_count,
            avg_chain_len: self.avg_chain_len(),
            max_chain_len: self.max_chain_len(),
            load_factor: self.load_factor(),
            resize_count: self.resize_count,
        }
    }

    fn resize(&mut self) {
        let new_cap = next_power_of_two(self.capacity.saturating_mul(2).max(2));
        let old_buckets = std::mem::replace(&mut self.buckets, vec![Vec::new(); new_cap]);
        self.capacity = new_cap;
        self.len = 0;

        for bucket in old_buckets {
            for (k, v) in bucket {
                let idx = hash_key(k, self.capacity);
                self.buckets[idx].push((k, v));
                self.len += 1;
            }
        }
        self.resize_count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_test() {
        let mut sc = SeparateChaining::new(4);
        sc.insert(1, 100);
        sc.insert(2, 200);
        assert_eq!(sc.get(1), Some(100));
        assert_eq!(sc.get(2), Some(200));
        assert_eq!(sc.get(3), None);
        assert!(sc.remove(1));
        assert!(!sc.remove(1));
        assert_eq!(sc.get(1), None);
    }
}
