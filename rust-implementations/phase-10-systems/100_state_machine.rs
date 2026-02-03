/// State Machine - Type-State Pattern
struct Locked;
struct Unlocked;

struct Door<State> {
    _state: std::marker::PhantomData<State>,
}

impl Door<Locked> {
    fn new() -> Self {
        Door {
            _state: std::marker::PhantomData,
        }
    }
    fn unlock(self) -> Door<Unlocked> {
        Door {
            _state: std::marker::PhantomData,
        }
    }
}

impl Door<Unlocked> {
    fn lock(self) -> Door<Locked> {
        Door {
            _state: std::marker::PhantomData,
        }
    }
    fn open(&self) {
        println!("Door is open!");
    }
}

// Compile-time state enforcement
fn main() {
    let locked_door = Door::<Locked>::new();
    // locked_door.open(); // Compile error! Can't open locked door

    let unlocked_door = locked_door.unlock();
    unlocked_door.open(); // OK!

    let locked_again = unlocked_door.lock();
    // locked_again.open(); // Compile error again!

    println!("Type-state pattern ensures correct usage at compile time");
}
