/// Declarative Macro - macro_rules! for DSL
macro_rules! vec_of_strings {
    ($($x:expr),*) => {
        vec![$($x.to_string()),*]
    };
}

macro_rules! hashmap {
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $(map.insert($key, $val);)*
        map
    }};
}

macro_rules! some_or_return {
    ($expr:expr) => {
        match $expr {
            Some(v) => v,
            None => return None,
        }
    };
}

fn main() {
    let strings = vec_of_strings!["hello", "world"];
    println!("Strings: {:?}", strings);

    let map = hashmap! {
        "one" => 1,
        "two" => 2,
    };
    println!("Map: {:?}", map);
}
