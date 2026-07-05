pub mod b_tree;
pub mod prefix_sum;

#[cfg(test)]
mod tests {
    fn go() {
        struct A {
            a: u64,
        }

        struct TupleExample(i32);

        let st = A { a: 1 };
        println!("{}", st.a);

        let tuple = TupleExample(1);
        println!("{}", tuple.0);
    }

    #[test]
    fn it_works() {
        go();
    }
}
