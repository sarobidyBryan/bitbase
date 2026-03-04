pub struct Number{
    pub value: String,
    pub base: u32,
}

impl Number {
    pub fn new(value: String, base:u32) -> Self{
        Self{value, base}
    }
}