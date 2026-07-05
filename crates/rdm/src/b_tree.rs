#[derive(Debug)]
struct TreeNode<K: Ord> {
    // [t - 1, 2t - 1]
    keys: Vec<K>,
    // [t, 2t]
    children: Vec<TreeNode<K>>,
    leaf: bool,
}

impl<K: Ord + Clone> TreeNode<K> {
    /// do binary search recursively until a key is found or not
    /// O(log n)
    fn search(&self, key: &K) -> bool {
        // if rust vec's binary search did not find the value
        // it will return the index where the value could be inserted
        match self.keys.binary_search(key) {
            Ok(_) => true,
            Err(i) => {
                // no more children, no more search needed
                if self.leaf {
                    return false;
                }
                // search the corresponding children position
                return self.children[i].search(key);
            }
        }
    }

    pub fn split_child(&mut self, index: usize, t: usize) {
        let child = &mut self.children[index];

        let middle_key = child.keys[t - 1].clone();

        // create the new right child
        // Vec::split_off(at) will:
        // - truncate the original vec to keep elements [0, at) in place
        // - return a newly allocated Vec containing elements [at, len)
        let truncated_keys = child.keys.split_off(t);
        let mut right = TreeNode {
            keys: truncated_keys,
            children: Vec::new(),
            leaf: child.leaf,
        };
        // if this is not a leaf node, split its children together
        if !child.leaf {
            let truncated_children = child.children.split_off(t);
            right.children = truncated_children;
        }

        // remove the middle value from the left child
        child.keys.pop();

        // insert the middle key
        self.keys.insert(index, middle_key);
        // insert back the right children
        self.children.insert(index + 1, right);
    }

    pub fn insert_non_full(&mut self, key: K, t: usize) {
        // find where the key should go
        let index = match self.keys.binary_search(&key) {
            // the key already exists in the node
            Ok(_) => return,
            // now we find a good place to search down
            Err(i) => i,
        };

        // if this is a leaf node, we just insert it at the index
        if self.leaf {
            self.keys.insert(index, key);
            return;
        }
        let child = &self.children[index];
        // internal node: otherwise we search the children
        // 1. check if the child node is full
        // if so we first split the node
        if child.keys.len() >= 2 * t - 1 {
            self.split_child(index, t);
            // after the spliting, the parent will have a new key
            // so we need to recompute the a new child position
        }

        // recompute
        let new_index = match self.keys.binary_search(&key) {
            Ok(_) => return,
            Err(i) => i,
        };
        // and do this recursively
        self.children[new_index].insert_non_full(key, t);
    }
}

#[derive(Debug)]
pub struct BTree<K: Ord> {
    root: TreeNode<K>,
    // t >= 2
    t: usize,
}

impl<K: Ord + Clone> BTree<K> {
    /// generate a new empty B-tree with given minimum degree
    pub fn new(t: usize) -> Self {
        assert!(t >= 2, "The minimum value for t is 2");
        BTree {
            root: TreeNode {
                keys: Vec::new(),
                children: Vec::new(),
                leaf: true,
            },
            t: t,
        }
    }

    /// search if a key is inside the b-tree
    pub fn search(&self, key: &K) -> bool {
        self.root.search(key)
    }

    pub fn insert(&mut self, key: K) {
        // check if the root is full otherwise we need to split
        if self.root.keys.len() >= 2 * self.t - 1 {
            // create a new root
            // old root is saved and new root is created
            let old_root = std::mem::replace(
                &mut self.root,
                TreeNode {
                    keys: Vec::new(),
                    children: Vec::new(),
                    leaf: true,
                },
            );

            // new root has the old root as its only child
            self.root.children.push(old_root);
            self.root.leaf = false;

            // then we split the old root
            self.root.split_child(0, self.t);
        }

        // now the root is not full, we do normal insert
        self.root.insert_non_full(key, self.t);
    }
}

#[cfg(test)]
mod test_b_tree {
    use super::*;

    // test that the tree will be constructed
    // and no keys are inside
    #[test]
    fn test_empty_tree() {
        let tree: BTree<i32> = BTree::new(3);
        assert!(!tree.search(&5));
    }

    #[test]
    fn test_insert_and_search() {
        let mut tree: BTree<i32> = BTree::new(3);
        tree.insert(1);
        tree.insert(2);
        tree.insert(3);
        tree.insert(4);
        tree.insert(5);
        tree.insert(6);
        tree.insert(7);
        tree.insert(8);
        tree.insert(9);
        tree.insert(10);

        assert!(tree.search(&1));
        assert!(tree.search(&2));
        assert!(tree.search(&5));
        assert!(tree.search(&6));
        assert!(tree.search(&10));
        assert!(!tree.search(&11));
        assert!(!tree.search(&15));
    }
}
