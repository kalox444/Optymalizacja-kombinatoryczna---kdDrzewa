mod kd_drzewo;

fn main(){
    let p = kd_drzewo::Punkt { x: 1, y: 2 };
    println!("punkty to {}, {}", p.x, p.y);
}
