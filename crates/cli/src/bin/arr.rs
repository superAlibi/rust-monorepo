fn main(){
    let mut v=vec![1,2,3];
    let num= &mut v[2];
    println!("{}",num);
    *num+=1;
    println!("{}",v[2]);

}