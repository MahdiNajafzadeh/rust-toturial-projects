type UsizeArray = [usize; 3];

fn main() {
    let array: UsizeArray = [1, 2, 3];
    for item in array {
        println!("item: {item}");
    }
}
