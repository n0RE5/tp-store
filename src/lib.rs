use std::collections::HashMap;
use std::sync::{Arc,RwLock};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

#[derive(Debug, Clone)]
pub struct KvStore {
    data: Arc<RwLock<HashMap<String, Value>>>
}
impl KvStore {
    pub fn new() -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new()))
        }
    }

    pub fn set(&self, key: String, value: Value) -> anyhow::Result<()> {
        let mut data = self.data.write().unwrap();
        data.insert(key, value);
        Ok(())
    }

    pub fn get(&self, key: &str) -> anyhow::Result<Option<Value>> {
        let data = self.data.read().unwrap();
        Ok(data.get(key).cloned())
    }

    pub fn delete(&self, key: &str) -> anyhow::Result<bool> {
        let mut data = self.data.write().unwrap();
        Ok(data.remove(key).is_some())
    }

    pub fn keys(&self) -> anyhow::Result<Vec<String>> {
        let data = self.data.read().unwrap();
        Ok(data.keys().cloned().collect())
    }
}