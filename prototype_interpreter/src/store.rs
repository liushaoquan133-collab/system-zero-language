use crate::eval::Value;

pub struct Store {
    values: Vec<Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Location(usize);

impl Store {
    pub fn new() -> Self {
        Store {
            values: Vec::<Value>::new(),
        }
    }

    pub fn allocate(&mut self, value: Value) -> Location {
        let location = Location(self.values.len());

        self.values.push(value);

        location
    }

    pub fn read(&self, location: Location) -> &Value {
        &self.values[location.0]
    }

    pub fn write(&mut self, location: Location, value: Value) {
        self.values[location.0] = value;
    }
}
