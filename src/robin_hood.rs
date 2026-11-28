use crate::hasher::{hash_key, next_power_of_two};

#[derive(Clone, Debug)]
pub enum RhSlot {
    Empty,
    Occupied {
        key: i64,
        val: i64,
        dist: usize,
    },
}

#[derive(Debug, Clone)]
pub struct Stats {
    pub load_factor: f64,
    pub avg_probe_dist: f64,
    pub max_probe_dist: usize,
    pub probe_count_total: usize,
    pub resize_count: usize,
    pub collision_count: usize,
}

pub struct RobinHood {
    slots: Vec<RhSlot>,
    len: usize,
    capacity: usize,
    insert_ops: usize,
    probe_count_total: usize,
    max_probe_dist: usize,
    collision_count: usize,
    resize_count: usize,
}

impl RobinHood {
    pub fn new(initial_capacity: usize) -> Self {
        let cap = if initial_capacity <= 1 {
            2
        } else {
            next_power_of_two(initial_capacity)
        };
        Self {
            slots: (0..cap).map(|_| RhSlot::Empty).collect(),
            len: 0,
            capacity: cap,
            insert_ops: 0,
            probe_count_total: 0,
            max_probe_dist: 0,
            collision_count: 0,
            resize_count: 0,
        }
    }

    pub fn insert(&mut self, key: i64, val: i64) {
        if self.load_factor() > 0.70 {
            self.resize();
        }
        self.insert_ops += 1;
        self.insert_internal(key, val);
    }

    fn insert_internal(&mut self, key: i64, val: i64) {
        let mut cur_key = key;
        let mut cur_val = val;
        let mut cur_dist = 0usize;

        loop {
            let abs_idx = (hash_key(cur_key, self.capacity) + cur_dist) % self.capacity;

            if cur_dist > self.max_probe_dist {
                self.max_probe_dist = cur_dist;
            }

            match &self.slots[abs_idx] {
                RhSlot::Empty => {
                    self.probe_count_total += cur_dist;
                    if cur_dist > 0 {
                        self.collision_count += 1;
                    }
                    self.slots[abs_idx] = RhSlot::Occupied {
                        key: cur_key,
                        val: cur_val,
                        dist: cur_dist,
                    };
                    self.len += 1;
                    return;
                }
                RhSlot::Occupied { key: k, .. } if *k == cur_key => {
                    if let RhSlot::Occupied { val: v, .. } = &mut self.slots[abs_idx] {
                        *v = cur_val;
                    }
                    return;
                }
                RhSlot::Occupied { dist: d, .. } if *d < cur_dist => {
                    self.collision_count += 1;
                    let (evict_key, evict_val, evict_dist) =
                        if let RhSlot::Occupied { key, val, dist } = &self.slots[abs_idx] {
                            (*key, *val, *dist)
                        } else {
                            unreachable!()
                        };
                    self.slots[abs_idx] = RhSlot::Occupied {
                        key: cur_key,
                        val: cur_val,
                        dist: cur_dist,
                    };
                    cur_key = evict_key;
                    cur_val = evict_val;
                    cur_dist = evict_dist + 1;
                }
                RhSlot::Occupied { .. } => {
                    self.collision_count += 1;
                    cur_dist += 1;
                }
            }
        }
    }

    pub fn get(&self, key: i64) -> Option<i64> {
        if self.capacity == 0 {
            return None;
        }
        let home = hash_key(key, self.capacity);
        for i in 0..self.capacity {
            let idx = (home + i) % self.capacity;
            match &self.slots[idx] {
                RhSlot::Empty => return None,
                RhSlot::Occupied { dist, .. } if *dist < i => return None,
                RhSlot::Occupied { key: k, val: v, .. } if *k == key => return Some(*v),
                RhSlot::Occupied { .. } => continue,
            }
        }
        None
    }

    pub fn remove(&mut self, key: i64) -> bool {
        if self.capacity == 0 {
            return false;
        }
        let home = hash_key(key, self.capacity);

        let mut found_idx: Option<usize> = None;
        for i in 0..self.capacity {
            let idx = (home + i) % self.capacity;
            match &self.slots[idx] {
                RhSlot::Empty => return false,
                RhSlot::Occupied { dist, .. } if *dist < i => return false,
                RhSlot::Occupied { key: k, .. } if *k == key => {
                    found_idx = Some(idx);
                    break;
                }
                RhSlot::Occupied { .. } => continue,
            }
        }

        let start = match found_idx {
            Some(i) => i,
            None => return false,
        };

        let mut current = start;
        loop {
            let next = (current + 1) % self.capacity;
            match &self.slots[next] {
                RhSlot::Empty => {
                    self.slots[current] = RhSlot::Empty;
                    break;
                }
                RhSlot::Occupied { dist, .. } if *dist == 0 => {
                    self.slots[current] = RhSlot::Empty;
                    break;
                }
                RhSlot::Occupied { key: k, val: v, dist: d } => {
                    let (k2, v2, d2) = (*k, *v, *d);
                    self.slots[current] = RhSlot::Occupied {
                        key: k2,
                        val: v2,
                        dist: d2 - 1,
                    };
                    current = next;
                }
            }
        }

        self.len -= 1;
        true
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

    pub fn avg_probe_dist(&self) -> f64 {
        if self.len == 0 {
            return 0.0;
        }
        let total: usize = self.slots.iter().map(|s| {
            if let RhSlot::Occupied { dist, .. } = s { *dist } else { 0 }
        }).sum();
        total as f64 / self.len as f64
    }

    pub fn max_probe_dist(&self) -> usize {
        self.slots.iter().map(|s| {
            if let RhSlot::Occupied { dist, .. } = s { *dist } else { 0 }
        }).max().unwrap_or(0)
    }

    pub fn probe_count_total(&self) -> usize {
        self.probe_count_total
    }

    pub fn collision_count(&self) -> usize {
        self.collision_count
    }

    pub fn resize_count(&self) -> usize {
        self.resize_count
    }

    pub fn stats(&self) -> Stats {
        Stats {
            load_factor: self.load_factor(),
            avg_probe_dist: self.avg_probe_dist(),
            max_probe_dist: self.max_probe_dist(),
            probe_count_total: self.probe_count_total,
            resize_count: self.resize_count,
            collision_count: self.collision_count,
        }
    }

    fn resize(&mut self) {
        let new_cap = next_power_of_two(self.capacity.saturating_mul(2).max(2));
        let old_slots = std::mem::replace(
            &mut self.slots,
            (0..new_cap).map(|_| RhSlot::Empty).collect(),
        );
        self.capacity = new_cap;
        self.len = 0;
        self.probe_count_total = 0;
        self.max_probe_dist = 0;

        for slot in old_slots {
            if let RhSlot::Occupied { key, val, .. } = slot {
                self.insert_internal(key, val);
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
        let mut rh = RobinHood::new(4);
        rh.insert(1, 10);
        rh.insert(2, 20);
        assert_eq!(rh.get(1), Some(10));
        assert_eq!(rh.get(2), Some(20));
        assert_eq!(rh.get(3), None);
        assert!(rh.remove(1));
        assert!(!rh.remove(1));
        assert_eq!(rh.get(1), None);
    }
}
