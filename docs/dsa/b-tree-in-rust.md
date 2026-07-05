# B-Tree from Scratch in Rust — A Step-by-Step Guide

## What is a B-Tree?

A **B-tree** is a self-balancing search tree. Unlike a binary tree where each node has at most 2 children, a B-tree node can have **many** children (hundreds or thousands). This makes B-trees the backbone of databases and file systems — fewer disk seeks because each node holds many keys.

### The One Parameter: `t` (minimum degree)

Every B-tree has a parameter called **`t`** (minimum degree):

| Rule | Value |
|------|-------|
| Max keys per node | `2t - 1` |
| Min keys per node (except root) | `t - 1` |
| Min children per internal node (except root) | `t` |
| Max children per internal node | `2t` |

For example, `t = 3` means each node holds 2–5 keys and 3–6 children.

### The Golden Rule

> **All leaves are at the same depth.** The tree grows upward from the root, never downward. This is what keeps it balanced.

---

## Step 1: Project Setup

Create the crate:

```bash
mkdir -p crates/b-tree-tutorial/src crates/b-tree-tutorial/tests
```

Create **`crates/b-tree-tutorial/Cargo.toml`**:

```toml
[package]
name = "b-tree-tutorial"
version = "0.1.0"
edition = "2021"

[dependencies]
```

Register it in the workspace by editing the root **`Cargo.toml`**. Since `members = ["crates/*"]` is already set, the `crates/b-tree-tutorial/` directory is automatically picked up — no change needed.

---

## Step 2: The Node Structure

Create **`crates/b-tree-tutorial/src/lib.rs`**:

```rust
/// A single node in the B-tree.
///
/// - `keys`: sorted array of keys, at most `2t - 1` elements.
/// - `children`: for internal nodes, `keys.len() + 1` children.
///   For leaf nodes, this is empty.
/// - `leaf`: whether this node is a leaf (has no children).
#[derive(Debug)]
struct BTreeNode<K: Ord> {
    keys: Vec<K>,
    children: Vec<BTreeNode<K>>,
    leaf: bool,
}
```

**Why `K: Ord`?** B-tree keys must be comparable so we can binary-search within a node and maintain sorted order.

**Why `Vec`?** In a real database you'd use a fixed-size array, but `Vec` is simpler for learning. The invariants (max keys = `2t - 1`) are enforced by our algorithms, not the data structure.

**Why a separate `leaf` flag?** When `leaf = true`, `children` is empty. We could infer this from `children.is_empty()`, but the flag makes intent clear and avoids edge cases where an internal node temporarily has no children during splits.

---

## Step 3: The B-Tree Struct

Add this to the same file:

```rust
/// A B-tree of minimum degree `t`.
///
/// - `root`: the root node. Starts as a leaf with 0 keys.
/// - `t`: the minimum degree (every node except root has at least `t - 1` keys).
#[derive(Debug)]
pub struct BTree<K: Ord> {
    root: BTreeNode<K>,
    t: usize,  // minimum degree (t >= 2)
}
```

**Why `t >= 2`?** With `t = 1`, a node could have 0–1 keys, degenerating into a binary tree. `t = 2` is the minimum meaningful B-tree (a 2-3-4 tree).

### Constructor

Inside `impl<K: Ord> BTree<K>`:

```rust
impl<K: Ord> BTree<K> {
    /// Creates a new empty B-tree with the given minimum degree.
    ///
    /// Panics if `t < 2`.
    pub fn new(t: usize) -> Self {
        assert!(t >= 2, "minimum degree must be at least 2");
        BTree {
            root: BTreeNode {
                keys: Vec::new(),
                children: Vec::new(),
                leaf: true,
            },
            t,
        }
    }
}
```

Now let's implement the operations on `BTreeNode` first, then expose them through `BTree`.

---

## Step 4: Search — O(log n)

The search is straightforward: at each node, find the first key ≥ the target, then either we found it or we recurse into the corresponding child.

Add this inside `impl<K: Ord> BTreeNode<K>`:

```rust
impl<K: Ord> BTreeNode<K> {
    /// Searches for `key` in the subtree rooted at this node.
    /// Returns `true` if found, `false` otherwise.
    fn search(&self, key: &K) -> bool {
        // Find the first index where keys[i] >= key
        match self.keys.binary_search(key) {
            Ok(_) => true,  // exact match
            Err(i) => {
                // `i` is where `key` would be inserted.
                // If this is a leaf, the key is not present.
                if self.leaf {
                    false
                } else {
                    // Recurse into the child at index `i`.
                    // Children[i] holds all keys < keys[i].
                    self.children[i].search(key)
                }
            }
        }
    }
}
```

**Why `binary_search`?** Because keys within a node are sorted. This gives us O(log t) comparisons per level, and there are O(log_t n) levels. Multiplying those together gives O(log n) comparisons for search.

**The `Err(i)` case:** `binary_search` returns `Err(i)` where `i` is the insertion point. In a B-tree:

- `children[0]` has keys `< keys[0]`
- `children[1]` has keys between `keys[0]` and `keys[1]`
- ...
- `children[i]` has keys between `keys[i-1]` and `keys[i]`
- `children[n]` has keys `> keys[n-1]`

So `Err(i)` means we should look in `children[i]`.

### Expose through BTree

```rust
impl<K: Ord> BTree<K> {
    pub fn search(&self, key: &K) -> bool {
        self.root.search(key)
    }
}
```

### Test It

Create **`crates/b-tree-tutorial/tests/b_tree_test.rs`**:

```rust
use b_tree_tutorial::BTree;

#[test]
fn test_empty_tree() {
    let tree: BTree<i32> = BTree::new(3);
    assert!(!tree.search(&5));
}
```

Run it:

```bash
cargo test -p b-tree-tutorial
```

It should pass: an empty tree contains nothing.

---

## Step 5: Insertion — The Heart of the B-Tree

Insertion is where B-trees get interesting. The key insight:

> **We never insert into a full node.** Before descending into a child, we check if it's full (`keys.len() == 2t - 1`). If so, we **split** it first.

This ensures that when we reach a leaf, it's never full, so insertion is always possible. And because we split on the way *down*, the tree grows *upward* at the root, keeping all leaves at the same depth.

### 5a: Split Child

When a child is full (`2t - 1` keys), we split it into two nodes of `t - 1` keys each, and promote the middle key to the parent.

```
Before split (t=3, full child has 5 keys):
Parent: [80]
         /    \
Child: [10,20,40,50,70] [90,100]   ← 5 keys = 2t-1, full

After split:
Parent: [40, 80]              ← middle key "40" promoted
         /   |    \
  [10,20] [50,70] [90,100]    ← left half, right half, existing sibling
```

Add to `BTreeNode`:

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Splits the child at `index` (which must be full).
    ///
    /// After split:
    /// - `self` (parent) gains one key and one child.
    /// - The full child is replaced by two half-full children.
    fn split_child(&mut self, index: usize, t: usize) {
        let child = &mut self.children[index];

        // The middle key (at index t-1) gets promoted to the parent.
        // Clone it BEFORE split_off moves the right half away.
        let middle_key = child.keys[t - 1].clone();

        // Create a new right sibling node.
        // split_off(t) takes keys[t..], child keeps keys[0..t-1] (including the middle).
        let mut right = BTreeNode {
            leaf: child.leaf,
            keys: child.keys.split_off(t),
            children: Vec::new(),
        };

        // If not a leaf, split the children too. children[t..] go to right.
        if !child.leaf {
            right.children = child.children.split_off(t);
        }

        // Remove the promoted middle key from the left child.
        // Now child has t-1 keys (the left half).
        child.keys.pop();

        // Insert the middle key and right child into the parent.
        self.keys.insert(index, middle_key);
        self.children.insert(index + 1, right);
    }
}
```

**Step-by-step trace of `split_child` (t=3, child has 5 keys `[A,B,C,D,E]`):**

| Step | `child.keys` | `right.keys` | Notes |
|------|-------------|-------------|-------|
| Initial | `[A,B,C,D,E]` | — | 5 keys = 2t-1, full |
| `middle_key = clone()` | `[A,B,C,D,E]` | — | middle = C (at index t-1=2) |
| `split_off(t=3)` | `[A,B,C]` | `[D,E]` | keys[3..] moves to right |
| `pop()` | `[A,B]` | `[D,E]` | removes C from left |
| After split | `[A,B]` | `[D,E]` | Left has t-1=2 keys, right has t-1=2 keys |

**For t=3, full means 5 keys (2t-1=5). But we split children that have 2t keys? No —** we call `split_child` when a child has `2t-1` keys (which is the max). After splitting, both halves have `t-1` keys. The middle key moves up to the parent. This is correct: the child had 2t-1 keys, we split into two nodes of t-1 keys each, plus one key promoted = (t-1) + 1 + (t-1) = 2t-1. ✓

### 5b: Insert Non-Full

This is the recursive insertion into a node that is guaranteed to be **not full**:

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Inserts `key` into the subtree rooted at this node.
    /// Precondition: this node is NOT full (has < 2t-1 keys).
    fn insert_non_full(&mut self, key: K, t: usize) {
        // Find where the key should go
        let i = match self.keys.binary_search(&key) {
            Ok(_) => return, // duplicate; B-trees typically don't allow duplicates
            Err(i) => i,
        };

        if self.leaf {
            // Leaf node: just insert the key
            self.keys.insert(i, key);
        } else {
            // Internal node: ensure child is not full before recursing
            if self.children[i].keys.len() == 2 * t - 1 {
                self.split_child(i, t);
                // After split, the parent has a new key at position i.
                // Recompute which child to descend into.
            }

            let child_idx = match self.keys.binary_search(&key) {
                Ok(_) => return,
                Err(j) => j,
            };

            self.children[child_idx].insert_non_full(key, t);
        }
    }
}
```

**Why recompute `child_idx` after split?** Before splitting, `i` pointed to the child where `key` belongs. After `split_child(i, t)`, the parent has a new key at `self.keys[i]` (the promoted middle key). If `key > self.keys[i]`, we now need to go to `children[i+1]` instead of `children[i]`. The second `binary_search` handles this correctly.

### 5c: The Public Insert

```rust
impl<K: Ord + Clone> BTree<K> {
    pub fn insert(&mut self, key: K) {
        // If root is full, we need to split it before inserting.
        // This creates a new root, which is how the tree grows upward.
        if self.root.keys.len() == 2 * self.t - 1 {
            let old_root = std::mem::replace(
                &mut self.root,
                BTreeNode {
                    keys: Vec::new(),
                    children: Vec::new(),
                    leaf: true,
                },
            );

            // New root has the old root as its only child
            self.root.children.push(old_root);
            self.root.leaf = false;

            // Split the old root (child 0 of new root)
            self.root.split_child(0, self.t);

            // Now the root is not full; proceed with normal insertion
        }

        self.root.insert_non_full(key, self.t);
    }
}
```

**This is the magic moment.** When the root is full, we create a new empty root, make the old root its child, and split it. The tree grows **one level taller** — but only at the top. Every leaf is still at the same depth. ✓

### Test Insertion

Add to the test file:

```rust
#[test]
fn test_insert_and_search() {
    let mut tree: BTree<i32> = BTree::new(3); // t=3, max 5 keys per node
    tree.insert(10);
    tree.insert(20);
    tree.insert(5);
    tree.insert(6);
    tree.insert(12);
    tree.insert(30);
    tree.insert(7);
    tree.insert(17);

    assert!(tree.search(&10));
    assert!(tree.search(&30));
    assert!(tree.search(&7));
    assert!(!tree.search(&99));
    assert!(!tree.search(&0));
}

#[test]
fn test_many_insertions() {
    let mut tree: BTree<i32> = BTree::new(2); // t=2, 2-3-4 tree
    for i in 0..100 {
        tree.insert(i);
    }
    for i in 0..100 {
        assert!(tree.search(&i), "should find {}", i);
    }
    assert!(!tree.search(&100));
}
```

---

## Step 6: Traversal (In-Order)

An in-order traversal visits all keys in sorted order. Add to `BTreeNode`:

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Collects all keys in sorted order via in-order traversal.
    fn traverse(&self, result: &mut Vec<K>) {
        for i in 0..self.keys.len() {
            if !self.leaf {
                self.children[i].traverse(result);
            }
            result.push(self.keys[i].clone());
        }
        if !self.leaf {
            self.children[self.keys.len()].traverse(result);
        }
    }
}
```

And expose it:

```rust
impl<K: Ord + Clone> BTree<K> {
    /// Returns all keys in sorted order.
    pub fn traverse(&self) -> Vec<K> {
        let mut result = Vec::new();
        self.root.traverse(&mut result);
        result
    }
}
```

Test:

```rust
#[test]
fn test_traversal_order() {
    let mut tree: BTree<i32> = BTree::new(3);
    let mut values: Vec<i32> = vec![15, 3, 8, 22, 1, 9, 16, 30, 42, 7];
    for &v in &values {
        tree.insert(v);
    }
    values.sort();
    assert_eq!(tree.traverse(), values);
}
```

---

## Step 7: Deletion — The Hard Part

Deletion is the most complex B-tree operation. The strategy:

### The Algorithm (3 Cases)

1. **If the key is in a leaf**: just remove it.
2. **If the key is in an internal node**:
   - If the left child has ≥ `t` keys, find the **predecessor** (largest key in left subtree), replace the key with it, then recursively delete the predecessor.
   - Else if the right child has ≥ `t` keys, find the **successor** (smallest key in right subtree), replace and delete.
   - Else (both children have only `t-1` keys), **merge** the key and both children into one node, then delete from the merged node.
3. **If the key is not in the current node**: before recursing, ensure the child has ≥ `t` keys. If it has only `t-1`:
   - Borrow from a sibling (if a sibling has ≥ `t` keys).
   - Otherwise, merge with a sibling.

### 7a: The `remove` Entry Point and Helpers

Add to `BTreeNode`:

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Returns the index of `key` if found, or the insertion point.
    fn find_key_index(&self, key: &K) -> Result<usize, usize> {
        self.keys.binary_search(key)
    }

    /// Removes `key` from the subtree rooted at this node.
    /// Returns `true` if the key was found and removed.
    ///
    /// Precondition: this node has at least `t` keys (unless it's the root).
    fn remove(&mut self, key: &K, t: usize) -> bool {
        match self.find_key_index(key) {
            Ok(idx) => {
                // CASE 1: Key found in this node
                if self.leaf {
                    // CASE 1a: In a leaf — simple removal
                    self.keys.remove(idx);
                    true
                } else {
                    // CASE 1b: In an internal node
                    self.remove_from_internal(idx, t)
                }
            }
            Err(idx) => {
                // CASE 2: Key not in this node
                if self.leaf {
                    false // key doesn't exist
                } else {
                    self.remove_from_subtree(idx, key, t)
                }
            }
        }
    }
}
```

### 7b: Remove from Internal Node (CASE 1b)

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Remove a key found in an internal node (CASE 1b)
    fn remove_from_internal(&mut self, idx: usize, t: usize) -> bool {
        let key = self.keys[idx].clone();

        // If left child has >= t keys, find predecessor
        if self.children[idx].keys.len() >= t {
            let pred = self.children[idx].get_predecessor();
            self.keys[idx] = pred.clone();
            self.children[idx].remove(&pred, t);
            true
        }
        // Else if right child has >= t keys, find successor
        else if self.children[idx + 1].keys.len() >= t {
            let succ = self.children[idx + 1].get_successor();
            self.keys[idx] = succ.clone();
            self.children[idx + 1].remove(&succ, t);
            true
        }
        // Else merge key and both children
        else {
            self.merge_children(idx, t);
            // Key has been moved into children[idx]; remove from there
            self.children[idx].remove(&key, t)
        }
    }

    /// Find the predecessor (rightmost key in the subtree).
    fn get_predecessor(&self) -> K {
        let mut node = self;
        while !node.leaf {
            node = &node.children[node.keys.len()];
        }
        node.keys.last().unwrap().clone()
    }

    /// Find the successor (leftmost key in the subtree).
    fn get_successor(&self) -> K {
        let mut node = self;
        while !node.leaf {
            node = &node.children[0];
        }
        node.keys[0].clone()
    }

    /// Merge children[idx] and children[idx+1] with keys[idx] in the middle.
    /// keys[idx] is absorbed into children[idx]; children[idx+1] is removed.
    fn merge_children(&mut self, idx: usize, _t: usize) {
        let key = self.keys.remove(idx);
        let right_child = self.children.remove(idx + 1);

        let left_child = &mut self.children[idx];

        // Insert parent key into the left child
        left_child.keys.push(key);

        // Append right child's keys
        left_child.keys.extend(right_child.keys);

        // Append right child's children
        if !left_child.leaf {
            left_child.children.extend(right_child.children);
        }
    }
}
```

### 7c: Remove from Subtree (CASE 2) — with Fill

```rust
impl<K: Ord + Clone> BTreeNode<K> {
    /// Handle CASE 2: key is not in this node, recurse into child.
    fn remove_from_subtree(&mut self, idx: usize, key: &K, t: usize) -> bool {
        // Ensure child[idx] has at least t keys before descending
        if self.children[idx].keys.len() < t {
            self.fill_child(idx, t);
        }

        // After fill, we may have merged children, so re-determine the index
        let child_idx = if idx > self.keys.len() {
            self.keys.len() // descend into the merged child (last one)
        } else {
            match self.keys.binary_search(key) {
                Ok(i) => {
                    // Key appeared during fill? Unlikely but handle gracefully.
                    return self.remove_from_internal(i, t);
                }
                Err(i) => i,
            }
        };

        self.children[child_idx].remove(key, t)
    }

    /// Ensure child at `idx` has at least `t` keys (borrow or merge).
    fn fill_child(&mut self, idx: usize, t: usize) {
        // Try to borrow from left sibling
        if idx > 0 && self.children[idx - 1].keys.len() >= t {
            self.borrow_from_left(idx);
        }
        // Try to borrow from right sibling
        else if idx < self.keys.len() && self.children[idx + 1].keys.len() >= t {
            self.borrow_from_right(idx);
        }
        // Merge with a sibling
        else {
            if idx < self.keys.len() {
                self.merge_children(idx, t);
            } else {
                self.merge_children(idx - 1, t);
            }
        }
    }

    /// Borrow a key from the left sibling through the parent.
    ///
    /// Before:  Parent: [P]     Child[idx-1]: [A,B,C]  Child[idx]: [  ] (needs key)
    ///          Parent key P moves down to child[idx], C moves up to parent
    /// After:   Parent: [C]     Child[idx-1]: [A,B]    Child[idx]: [P]
    fn borrow_from_left(&mut self, idx: usize) {
        let (left_side, right_side) = self.children.split_at_mut(idx);
        let left_sibling = &mut left_side[idx - 1];
        let child = &mut right_side[0];

        // Parent key moves down to front of child
        child.keys.insert(0, self.keys[idx - 1].clone());

        // Last key of left sibling moves up to parent
        self.keys[idx - 1] = left_sibling.keys.pop().unwrap();

        // If not leaf, move the last child of left sibling to front of child
        if !child.leaf {
            let left_last_child = left_sibling.children.pop().unwrap();
            child.children.insert(0, left_last_child);
        }
    }

    /// Borrow a key from the right sibling through the parent.
    ///
    /// Before:  Parent: [P]     Child[idx]: [  ] (needs key)  Child[idx+1]: [A,B,C]
    ///          Parent key P moves down to child[idx], A moves up to parent
    /// After:   Parent: [A]     Child[idx]: [P]                Child[idx+1]: [B,C]
    fn borrow_from_right(&mut self, idx: usize) {
        let (left_side, right_side) = self.children.split_at_mut(idx + 1);
        let child = &mut left_side[idx];
        let right_sibling = &mut right_side[0];

        // Parent key moves down to end of child
        child.keys.push(self.keys[idx].clone());

        // First key of right sibling moves up to parent
        self.keys[idx] = right_sibling.keys.remove(0);

        // If not leaf, move the first child of right sibling to end of child
        if !child.leaf {
            let right_first_child = right_sibling.children.remove(0);
            child.children.push(right_first_child);
        }
    }
}
```

**Why `split_at_mut`?** Rust does not allow two mutable borrows from the same `Vec` using separate index expressions, even when the indexes are different. `split_at_mut` proves to the compiler that the child and sibling come from non-overlapping slices.

### 7d: Expose `remove` from `BTree`

```rust
impl<K: Ord + Clone> BTree<K> {
    /// Removes a key from the tree. Returns `true` if the key was present.
    pub fn remove(&mut self, key: &K) -> bool {
        let removed = self.root.remove(key, self.t);

        // If root has no keys but has a child, make that child the new root.
        // This is how the tree shrinks in height.
        if self.root.keys.is_empty() && !self.root.leaf {
            self.root = self.root.children.remove(0);
        }

        removed
    }
}
```

### 7e: Test Deletion

Add to the test file:

```rust
#[test]
fn test_remove_leaf() {
    let mut tree: BTree<i32> = BTree::new(3);
    for i in 0..10 {
        tree.insert(i);
    }
    assert!(tree.remove(&5));
    assert!(!tree.search(&5));
    assert!(tree.search(&4));
    assert!(tree.search(&6));
    assert!(!tree.remove(&99)); // removing non-existent key
}

#[test]
fn test_remove_internal() {
    let mut tree: BTree<i32> = BTree::new(3);
    let values = vec![10, 20, 5, 6, 12, 30, 7, 17, 3, 8, 25, 40, 1, 35];
    for &v in &values {
        tree.insert(v);
    }
    assert!(tree.remove(&10));
    assert!(!tree.search(&10));
    assert!(tree.remove(&30));
    assert!(!tree.search(&30));

    // All other values should still be present
    let remaining: Vec<i32> = values
        .iter()
        .filter(|&&v| v != 10 && v != 30)
        .cloned()
        .collect();
    for v in &remaining {
        assert!(tree.search(v), "should find {}", v);
    }

    // Traversal should still be sorted
    let mut sorted = remaining.clone();
    sorted.sort();
    assert_eq!(tree.traverse(), sorted);
}

#[test]
fn test_remove_all() {
    let mut tree: BTree<i32> = BTree::new(2);
    for i in 0..50 {
        tree.insert(i);
    }
    for i in 0..50 {
        assert!(tree.remove(&i), "should remove {}", i);
    }
    assert!(tree.traverse().is_empty());
    // Insert again after emptying
    tree.insert(42);
    assert!(tree.search(&42));
}

#[test]
fn test_stress() {
    let mut tree: BTree<i32> = BTree::new(2);
    // Insert
    for i in 0..200 {
        tree.insert(i);
    }
    // Remove evens
    for i in (0..200).step_by(2) {
        assert!(tree.remove(&i));
    }
    // Check odds remain
    for i in (1..200).step_by(2) {
        assert!(tree.search(&i), "should find {}", i);
    }
    // Check evens are gone
    for i in (0..200).step_by(2) {
        assert!(!tree.search(&i));
    }
}
```

---

## Visual Summary: Insert and Delete in Action

Here's how insertions look visually with `t = 2` (a 2-3-4 tree):

```
INSERT 1,2,3,4,5,6,7...

Insert 1:     [1]

Insert 2:     [1,2]

Insert 3:     [1,2,3]  ← full, but still valid

Insert 4:     Root is full before insertion, so split first:

              [2]
              / \
           [1] [3,4]

Insert 5:     [2]
              / \
           [1] [3,4,5]  ← full, but still valid

Insert 6:     Right child is full before descent, so split it:

              [2,4]
              / |  \
            [1][3][5,6]
```

And deletion:

```
DELETE 2 from the tree above:

  - 2 is in internal node [2,4]
  - Left child [1] has < t keys (only 1)
  - Right child [3] has < t keys (only 1)
  - Merge: absorb 2 into [1], merge [1] and [3] → [1,2,3]
  - Remove 2 from merged child → [1,3]

  Result:    [4]
             / \
         [1,3] [5,6]
```

---

## Final File Structure

```
crates/b-tree-tutorial/
├── Cargo.toml
├── src/
│   └── lib.rs          # All the code above, in order
└── tests/
    └── b_tree_test.rs   # All tests above
```

To compile and test:

```bash
cargo build -p b-tree-tutorial
cargo test -p b-tree-tutorial
```

---

## Key Takeaways

| Concept | Why It Matters |
|---------|---------------|
| **Split on the way down** | Guarantees leaves stay at the same depth; tree grows upward |
| **`t` (minimum degree)** | Controls fan-out; larger `t` = shallower tree, fewer disk seeks |
| **Borrow before merge** | Keeps the tree from shrinking unnecessarily |
| **Root can have fewer than `t-1` keys** | The only exception to the minimum-key rule |
| **Search is O(log n)** | O(log_t n) levels times O(log t) comparisons per node |
| **Insertion/deletion visit O(log_t n) nodes** | With `Vec`, shifting keys inside a node can add O(t) work per level |

---

## Going Further

Once you've mastered this basic implementation, here are ideas to extend it:

1. **Pretty-printer** — write a recursive `Display` impl that indents each level so you can see the tree structure.
2. **Range queries** — given `[low, high]`, return all keys in that range efficiently.
3. **Generic storage** — instead of `Vec`, accept a configurable page size and use fixed-size arrays for a more realistic disk-oriented B-tree.
4. **B+ Tree variant** — store all data in leaves (internal nodes only hold routing keys), with leaves linked together for efficient range scans.
5. **Concurrent B-tree** — use read-write locks on nodes to allow concurrent readers.
