fn main(){

	let a1=0b1010_1000;
	let a2=0b1010_1110;
	println!("{:08b}  {}",a1,a1 );
	println!("{:08b}  {}",a2,a2 );
	println!("{:08b}  {}",a1|a2,a1|a2  );
	println!("{:08b}  {}",a1&a2,a1&a2  );
	println!("{:08b}  {}",a1^a2,a1^a2  );
	println!("{:08b}  {}",a1<<2,a1<<2  );
	println!("{:08b}  {}",a1>>1,a1>>1  );




}