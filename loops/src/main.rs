fn main(){

    //rust has threee types of loops 
    // loop,while,for

    // loop {
    //     println!("hii loop");
    // }

    let mut counter =0;

    let _result = loop{
        counter +=1;
        if counter==10{
            break counter*2;
        }
    };
   
    // 'loop_name:loop{
    //     break 'loop_name;

    // }

    let mut count=0;
    while count!=10{
        println!("the count is {count}", );
        count+=1;


    }

    let r=[2,3,4,5,6];
    for i in r{
        println!("{i}")
    }
}



