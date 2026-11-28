use crate::hasher::{hash_key, next_power_of_two};

#[derive(Clone, Debug)]
pub enum Slot {
    Empty,
    Occupied(i64, i64),
    Tombstone,
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub collisions: usize,
    pub tombstones: usize,
    pub load_factor: f64,
    pub avg_probe_count: f64,
    pub max_probe_run: usize,
    pub resize_count: usize,
}

pub struct LinearProbing {
    slots: Vec<Slot>,
    len: usize,
    capacity: usize,
    insert_ops: usize,
    collision_count: usize,
    tombstone_count: usize,
    probe_count_total: usize,
    resize_count: usize,
}

impl LinearProbing {
    pub fn new(initial_capacity: usize) -> Self {
        let cap = if initial_capacity <= 1 {
            2
        } else {
            next_power_of_two(initial_capacity)
        };
        Self {
            slots: (0..cap).map(|_| Slot::Empty).collect(),
            len: 0,
            capacity: cap,
            insert_ops: 0,
            collision_count: 0,
            tombstone_count: 0,
            probe_count_total: 0,
            resize_count: 0,
        }
    }

    pub fn insert(&mut self, key: i64, val: i64) {
        if self.fill_ratio() > 0.70 {
            self.resize();
        }

        self.insert_ops += 1;
        let start = hash_key(key, self.capacity);
        let mut first_tombstone: Option<usize> = None;
        let mut probes = 0usize;

        for i in 0..self.capacity {
            let idx = (start + i) % self.capacity;
            probes += 1;

            match &self.slots[idx] {
                Slot::Empty => {
                    let insert_at = first_tombstone.unwrap_or(idx);
                    if i > 0 {
                        self.collision_count += 1;
                    }
                    if first_tombstone.is_some() && insert_at != idx {
                        self.tombstone_count -= 1;
                    }
                    self.slots[insert_at] = Slot::Occupied(key, val);
                    self.len += 1;
                    break;
                }
                Slot::Tombstone => {
                    if first_tombstone.is_none() {
                        first_tombstone = Some(idx);
                    }
                    if i > 0 {
                        self.collision_count += 1;
                    }
                }
                Slot::Occupied(k, _) if *k == key => {
                    if let Slot::Occupied(_, v) = &mut self.slots[idx] {
                        *v = val;
                    }
                    break;
                }
                Slot::Occupied(_, _) => {
                    if i > 0 || first_tombstone.is_some() {
                        self.collision_count += 1;
                    }
                }
            }
        }

        self.probe_count_total += probes;
    }

    pub fn get(&self, key: i64) -> Option<i64> {
        if self.capacity == 0 {
            return None;
        }
        let start = hash_key(key, self.capacity);
        for i in 0..self.capacity {
            let idx = (start + i) % self.capacity;
            match &self.slots[idx] {
                Slot::Empty => return None,
                Slot::Tombstone => continue,
                Slot::Occupied(k, v) if *k == key => return Some(*v),
                Slot::Occupied(_, _) => continue,
            }
        }
        None
    }

    pub fn remove(&mut self, key: i64) -> bool {
        if self.capacity == 0 {
            return false;
        }
        let start = hash_key(key, self.capacity);
        for i in 0..self.capacity {
            let idx = (start + i) % self.capacity;
            match &self.slots[idx] {
                Slot::Empty => return false,
                Slot::Tombstone => continue,
                Slot::Occupied(k, _) if *k == key => {
                    self.slots[idx] = Slot::Tombstone;
                    self.len -= 1;
                    self.tombstone_count += 1;
                    return true;
                }
                Slot::Occupied(_, _) => continue,
            }
        }
        false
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

    pub fn fill_ratio(&self) -> f64 {
        if self.capacity == 0 {
            return 0.0;
        }
        (self.len + self.tombstone_count) as f64 / self.capacity as f64
    }

    pub fn collision_count(&self) -> usize {
        self.collision_count
    }

    pub fn tombstone_count(&self) -> usize {
        self.tombstone_count
    }

    pub fn avg_probe_count(&self) -> f64 {
        if self.insert_ops == 0 {
            return 0.0;
        }
        self.probe_count_total as f64 / self.insert_ops as f64
    }

    pub fn max_probe_run(&self) -> usize {
        if self.capacity == 0 {
            return 0;
        }
        let n = self.capacity;
        let mut max_run = 0usize;
        let mut current = 0usize;
        for i in 0..(2 * n) {
            let idx = i % n;
            match &self.slots[idx] {
                Slot::Empty => {
                    max_run = max_run.max(current);
                    current = 0;
                    if i >= n {
                        break;
                    }
                }
                _ => current += 1,
            }
        }
        max_run.max(current)
    }

    pub fn resize_count(&self) -> usize {
        self.resize_count
    }

    pub fn stats(&self) -> Stats {
        Stats {
            collisions: self.collision_count,
            tombstones: self.tombstone_count,
            load_factor: self.load_factor(),
            avg_probe_count: self.avg_probe_count(),
            max_probe_run: self.max_probe_run(),
            resize_count: self.resize_count,
        }
    }

    fn resize(&mut self) {
        let new_cap = next_power_of_two(self.capacity.saturating_mul(2).max(2));
        let old_slots = std::mem::replace(
            &mut self.slots,
            (0..new_cap).map(|_| Slot::Empty).collect(),
        );
        self.capacity = new_cap;
        self.len = 0;
        self.tombstone_count = 0;

        for slot in old_slots {
            if let Slot::Occupied(k, v) = slot {
                let start = hash_key(k, self.capacity);
                for i in 0..self.capacity {
                    let idx = (start + i) % self.capacity;
                    if let Slot::Empty = &self.slots[idx] {
                        self.slots[idx] = Slot::Occupied(k, v);
                        self.len += 1;
                        break;
                    }
                }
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
        let mut lp = LinearProbing::new(4);
        lp.insert(1, 10);
        lp.insert(2, 20);
        assert_eq!(lp.get(1), Some(10));
        assert_eq!(lp.get(2), Some(20));
        assert_eq!(lp.get(3), None);
        assert!(lp.remove(1));
        assert!(!lp.remove(1));
        assert_eq!(lp.get(1), None);
    }
}
