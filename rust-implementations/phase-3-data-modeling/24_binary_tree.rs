/// Binary Tree Traversal
///
/// # Rust Features Demonstrated
/// - **Box & Option Combo**: Standard "Safe Rust" tree definition
/// - **Recursive Structures**: Box<TreeNode<T>> for heap-allocated children
/// - **Pattern Matching**: if let Some(n) for optional children
///
/// # Algorithm
/// Traverse binary tree in different orders:
/// - Inorder: Left, Root, Right
/// - Preorder: Root, Left, Right
/// - Postorder: Left, Right, Root
///
/// # Complexity
/// - All traversals: O(n) time, O(h) space (h = height)

/// Binary Tree Node
#[derive(Debug, Clone)]
struct TreeNode<T> {
    val: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl<T> TreeNode<T> {
    fn new(val: T) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }

    fn with_children(
        val: T,
        left: Option<Box<TreeNode<T>>>,
        right: Option<Box<TreeNode<T>>>,
    ) -> Self {
        TreeNode { val, left, right }
    }
}

/// Inorder traversal: Left -> Root -> Right
fn inorder<T: Clone>(node: &Option<Box<TreeNode<T>>>) -> Vec<T> {
    let mut result = Vec::new();
    inorder_helper(node, &mut result);
    result
}

fn inorder_helper<T: Clone>(node: &Option<Box<TreeNode<T>>>, result: &mut Vec<T>) {
    if let Some(n) = node {
        inorder_helper(&n.left, result);
        result.push(n.val.clone());
        inorder_helper(&n.right, result);
    }
}

/// Preorder traversal: Root -> Left -> Right
fn preorder<T: Clone>(node: &Option<Box<TreeNode<T>>>) -> Vec<T> {
    let mut result = Vec::new();
    preorder_helper(node, &mut result);
    result
}

fn preorder_helper<T: Clone>(node: &Option<Box<TreeNode<T>>>, result: &mut Vec<T>) {
    if let Some(n) = node {
        result.push(n.val.clone());
        preorder_helper(&n.left, result);
        preorder_helper(&n.right, result);
    }
}

/// Postorder traversal: Left -> Right -> Root
fn postorder<T: Clone>(node: &Option<Box<TreeNode<T>>>) -> Vec<T> {
    let mut result = Vec::new();
    postorder_helper(node, &mut result);
    result
}

fn postorder_helper<T: Clone>(node: &Option<Box<TreeNode<T>>>, result: &mut Vec<T>) {
    if let Some(n) = node {
        postorder_helper(&n.left, result);
        postorder_helper(&n.right, result);
        result.push(n.val.clone());
    }
}

/// Level order traversal (BFS)
fn level_order<T: Clone>(root: &Option<Box<TreeNode<T>>>) -> Vec<Vec<T>> {
    use std::collections::VecDeque;

    let mut result = Vec::new();
    if root.is_none() {
        return result;
    }

    let mut queue = VecDeque::new();
    queue.push_back(root.as_ref().unwrap().as_ref());

    while !queue.is_empty() {
        let level_size = queue.len();
        let mut current_level = Vec::new();

        for _ in 0..level_size {
            if let Some(node) = queue.pop_front() {
                current_level.push(node.val.clone());

                if let Some(ref left) = node.left {
                    queue.push_back(left.as_ref());
                }
                if let Some(ref right) = node.right {
                    queue.push_back(right.as_ref());
                }
            }
        }

        result.push(current_level);
    }

    result
}

/// Calculate tree height
fn height<T>(node: &Option<Box<TreeNode<T>>>) -> usize {
    match node {
        None => 0,
        Some(n) => 1 + height(&n.left).max(height(&n.right)),
    }
}

/// Count nodes
fn count_nodes<T>(node: &Option<Box<TreeNode<T>>>) -> usize {
    match node {
        None => 0,
        Some(n) => 1 + count_nodes(&n.left) + count_nodes(&n.right),
    }
}

/// Helper to create a boxed node
fn node<T>(
    val: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
) -> Option<Box<TreeNode<T>>> {
    Some(Box::new(TreeNode::with_children(val, left, right)))
}

fn leaf<T>(val: T) -> Option<Box<TreeNode<T>>> {
    Some(Box::new(TreeNode::new(val)))
}

fn main() {
    println!("=== Binary Tree Traversal ===\n");

    // Build tree:
    //        1
    //       / \
    //      2   3
    //     / \
    //    4   5

    let tree = node(1, node(2, leaf(4), leaf(5)), leaf(3));

    println!("Tree structure:");
    println!("       1");
    println!("      / \\");
    println!("     2   3");
    println!("    / \\");
    println!("   4   5\n");

    println!("Inorder (L-Root-R):   {:?}", inorder(&tree));
    println!("Preorder (Root-L-R):  {:?}", preorder(&tree));
    println!("Postorder (L-R-Root): {:?}", postorder(&tree));
    println!("Level order:          {:?}", level_order(&tree));
    println!();
    println!("Height: {}", height(&tree));
    println!("Node count: {}", count_nodes(&tree));

    println!("\n=== Rust Feature: Box & Option ===");
    println!();
    println!("Standard tree definition in Rust:");
    println!("  struct TreeNode<T> {{");
    println!("      val: T,");
    println!("      left: Option<Box<TreeNode<T>>>,");
    println!("      right: Option<Box<TreeNode<T>>>,");
    println!("  }}");
    println!();
    println!("• Option handles the case of no child");
    println!("• Box provides heap allocation for recursion");
    println!();
    println!("Pattern matching enables elegant traversal:");
    println!("  if let Some(n) = node {{");
    println!("      // process n.val, n.left, n.right");
    println!("  }}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tree() -> Option<Box<TreeNode<i32>>> {
        node(1, node(2, leaf(4), leaf(5)), leaf(3))
    }

    #[test]
    fn test_inorder() {
        assert_eq!(inorder(&sample_tree()), vec![4, 2, 5, 1, 3]);
    }

    #[test]
    fn test_preorder() {
        assert_eq!(preorder(&sample_tree()), vec![1, 2, 4, 5, 3]);
    }

    #[test]
    fn test_postorder() {
        assert_eq!(postorder(&sample_tree()), vec![4, 5, 2, 3, 1]);
    }

    #[test]
    fn test_level_order() {
        assert_eq!(
            level_order(&sample_tree()),
            vec![vec![1], vec![2, 3], vec![4, 5]]
        );
    }

    #[test]
    fn test_height() {
        assert_eq!(height(&sample_tree()), 3);
        assert_eq!(height(&None::<Box<TreeNode<i32>>>), 0);
        assert_eq!(height(&leaf(1)), 1);
    }

    #[test]
    fn test_count() {
        assert_eq!(count_nodes(&sample_tree()), 5);
    }
}
