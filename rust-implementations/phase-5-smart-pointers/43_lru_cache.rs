use std::cell::RefCell;
/// LRU Cache - HashMap + Doubly Linked List for O(1) operations
use std::collections::HashMap;
use std::rc::Rc;

struct LRUNode<K, V> {
    key: K,
    val: V,
    prev: Option<Rc<RefCell<LRUNode<K, V>>>>,
    next: Option<Rc<RefCell<LRUNode<K, V>>>>,
}

struct LRUCache<K: Clone + std::hash::Hash + Eq, V: Clone> {
    capacity: usize,
    map: HashMap<K, Rc<RefCell<LRUNode<K, V>>>>,
    head: Option<Rc<RefCell<LRUNode<K, V>>>>,
    tail: Option<Rc<RefCell<LRUNode<K, V>>>>,
}

// Simplified LRU using LinkedHashMap pattern
use std::collections::VecDeque;

struct SimpleLRU<K, V> {
    capacity: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: Clone + Eq + std::hash::Hash, V> SimpleLRU<K, V> {
    fn new(capacity: usize) -> Self {
        SimpleLRU {
            capacity,
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&mut self, key: &K) -> Option<&V> {
        if self.map.contains_key(key) {
            self.order.retain(|k| k != key);
            self.order.push_back(key.clone());
            self.map.get(key)
        } else {
            None
        }
    }

    fn put(&mut self, key: K, val: V) {
        if self.map.contains_key(&key) {
            self.order.retain(|k| k != &key);
        } else if self.map.len() >= self.capacity {
            if let Some(old) = self.order.pop_front() {
                self.map.remove(&old);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, val);
    }
}

fn main() {
    let mut cache = SimpleLRU::new(2);
    cache.put(1, "one");
    cache.put(2, "two");
    println!("Get 1: {:?}", cache.get(&1));
    cache.put(3, "three"); // Evicts 2
    println!("Get 2: {:?}", cache.get(&2)); // None
}
