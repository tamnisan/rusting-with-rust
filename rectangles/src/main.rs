struct Rectangle{
    width:u32,
    height:u32,
}

fn main() {
    // let length=11;
    // let breadth=22;
    // let area_of_rectangle=area(length,breadth);
    // let rect=(22,33);
    let rect=Rectangle{
        width:33,
        height:44,
    };

    println!("{}",area(rect) );
}

// fn area(length:i32,breadth:i32)->i32{
//     length*breadth
// }

// fn area(rect:(i32,i32))->i32{
//     // let (x,y)=rect;
//     // x*y
//     rect.0*rect.1
// }

fn area(rect:Rectangle)->u32{

    rect.height*rect.width
}
