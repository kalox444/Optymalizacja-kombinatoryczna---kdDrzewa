mod kd_drzewo;

use std::io;


fn main(){
    // let p = kd_drzewo::Punkt{ x: 1, y: 2 }; 
    // println!("punkty to {}, {}", p.x, p.y);

    println!("Podaj wymiary i liczbe punktow");

    let mut tekst_z_terminala = String::new();

    io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

    let mut kawalki = tekst_z_terminala.split_whitespace();


    let ilosc_wymiarow: usize = kawalki.next().unwrap().parse().unwrap();


    let ilosc_punktow: usize = kawalki.next().unwrap().parse().unwrap();

    println!(" Wymiar --- {} \n liczba punktow --- {}", ilosc_wymiarow, ilosc_punktow);



    let mut punkty: Vec<kd_drzewo::Punkt> = Vec::new();

    for _ in 0..ilosc_punktow {
        let mut tekst_z_terminala = String::new();

        io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

        let mut kawalki = tekst_z_terminala.split_whitespace();

        let x = kawalki.next().unwrap().parse::<i64>().unwrap();        
        
        let y = kawalki.next().unwrap().parse::<i64>().unwrap();        

        punkty.push(kd_drzewo::Punkt{ x, y });
    }


    

    for punkt in &punkty {
        println!("Punkt: ({}, {})", punkt.x, punkt.y);
    }

}
