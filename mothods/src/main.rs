   #[derive(Debug)]
    struct Rectangle {
        length:i32,
        breadth:i32,
        
    }

    impl Rectangle {
        fn area(&self)->i32{
           self.breadth*self.length
        }
        
        fn can_contain(&self,rect :&Rectangle)->bool{
            if self.length>=rect.length && self.breadth>=rect.breadth{
                true
            }else{
                false
            }

        }

    //       fn can_hold(&self, other: &Rectangle) -> bool {
    //     self.width > other.width && self.height > other.height
    // }


    //all the function defined inside impl bolck are called associated function and not all associated function contain self and as they dont need their instance 


    //String::from  this is a type of associated function

    // Associated functions that aren’t methods are often used for constructors that will return a new instance of the struct.

    // for example

    // impl Rectangle {
    // fn square(size: u32) -> Self {
    //     Self {
    //         width: size,
    //         height: size,
    //     }
    // }
// }
    
// To call this associated function, we use the :: syntax with the struct name; let sq = Rectangle::square(3)





    }


fn main() {
    let rect1=Rectangle{
        length:34,
        breadth:44,
    };
    let rect2=Rectangle{
        length:23,
        breadth:23,
    };
    println!("the area of the ractangle 1 is {}",rect1.area());
    println!("the area of the ractangle 2 is {}",rect2.area());
    println!("can the Rectangle contain {}",rect1.can_contain(&rect2));
    //If we wanted to change the instance that we’ve called the method on as part of what the method does, we’d use &mut self as the

}
