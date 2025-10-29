mod things {

    #[derive(Debug)]
    pub struct Car {
        name: String,
        gas: i32,
    }

    impl Car {
        pub fn new() -> Self {
            return Self {
                name: String::from(""),
                gas: 0,
            };
        }
        pub fn set_name(&mut self, name: String) -> &Car {
            self.name = name;
            return self;
        }
        pub fn set_gas(&mut self, gas: i32) -> &Car {
            self.gas = gas;
            return self;
        }
    }
}

fn main() {
    let mut car: things::Car = things::Car::new();
    car.set_name(String::from("BMW"));
    car.set_gas(100);
    println!("{:?}", car);
}
