use std::collections::HashMap;

pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    pub fn new() -> KvStore {
        KvStore {
            map: HashMap::new(),
        }
    }
    pub fn set(&mut self, _key: String, _value: String) -> () {
        self.map.insert(_key, _value);
    }
    pub fn get(&self, _key: String) -> Option<String> {
        self.map.get(&_key).cloned()
    }
    pub fn remove(&mut self, _key: String) -> () {
        self.map.remove(&_key);
    }
}
