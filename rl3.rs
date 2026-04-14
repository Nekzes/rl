use std::io;
fn main(){
    let mut target_in = String::new();
    let mut list = Vec::new();
    io::stdin().read_line(& mut target_in).expect("erorr");
    let target: i64 = target_in.trim().parse().expect("erorr");
    for i in 1..=target {
        list.push(i);
        if i % 10000 == 0{
            println!("Закинуто 10000");
        }
    }
    println!("Готово итоговый размер: {}", list.len());
    io::stdin().read_line(& mut target_in).expect("erorr");
}
