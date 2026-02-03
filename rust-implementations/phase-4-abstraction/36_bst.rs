/// Binary Search Tree - Generic implementation with impl<T: Ord>
struct BST<T: Ord> {
    root: Option<Box<BSTNode<T>>>,
}

struct BSTNode<T: Ord> {
    val: T,
    left: Option<Box<BSTNode<T>>>,
    right: Option<Box<BSTNode<T>>>,
}

impl<T: Ord> BST<T> {
    fn new() -> Self {
        BST { root: None }
    }

    fn insert(&mut self, val: T) {
        fn insert_node<T: Ord>(node: &mut Option<Box<BSTNode<T>>>, val: T) {
            match node {
                None => {
                    *node = Some(Box::new(BSTNode {
                        val,
                        left: None,
                        right: None,
                    }))
                }
                Some(n) => {
                    if val < n.val {
                        insert_node(&mut n.left, val);
                    } else {
                        insert_node(&mut n.right, val);
                    }
                }
            }
        }
        insert_node(&mut self.root, val);
    }

    fn contains(&self, val: &T) -> bool {
        fn search<T: Ord>(node: &Option<Box<BSTNode<T>>>, val: &T) -> bool {
            match node {
                None => false,
                Some(n) => {
                    if val == &n.val {
                        true
                    } else if val < &n.val {
                        search(&n.left, val)
                    } else {
                        search(&n.right, val)
                    }
                }
            }
        }
        search(&self.root, val)
    }
}

fn main() {
    let mut bst = BST::new();
    for v in [5, 3, 7, 2, 4, 6, 8] {
        bst.insert(v);
    }
    println!("Contains 4: {}", bst.contains(&4));
    println!("Contains 9: {}", bst.contains(&9));
}
