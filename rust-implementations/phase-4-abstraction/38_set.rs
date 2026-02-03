/// Set Implementation - NewType pattern wrapping Vec
struct Set<T>(Vec<T>);

impl<T: PartialEq> Set<T> {
    fn new() -> Self {
        Set(Vec::new())
    }
    fn add(&mut self, elem: T) {
        if !self.0.contains(&elem) {
            self.0.push(elem);
        }
    }
    fn contains(&self, elem: &T) -> bool {
        self.0.contains(elem)
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

fn main() {
    let mut set = Set::new();
    set.add(1);
    set.add(2);
    set.add(1);
    println!("Length: {} (added 1 twice but stored once)", set.len());
}
