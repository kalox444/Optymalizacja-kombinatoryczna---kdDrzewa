mod kd_drzewo;

use std::io;


fn main(){
    // let p = kd_drzewo::Punkt{ x: 1, y: 2 }; 
    // println!("punkty to {}, {}", p.x, p.y);

    println!("Podaj wymiary i liczbe punktow");

    let mut tekst_z_terminala = String::new();

    io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

    let mut kawalki = tekst_z_terminala.split_whitespace();




    let pierwsza_liczba = match kawalki.next() {
        Some(tekst) => tekst,
        None => panic!("Brakuje ilosci wymiarow!"),
    };
    let ilosc_wymiarow: i32 = match pierwsza_liczba.parse::<i32>() {
        Ok(liczba) => liczba,
        Err(_) => panic!("Niepoprawna liczba wymiarow!"),
    };



    let druga_liczba = match kawalki.next(){
        Some(tekst) => tekst,
        None => panic!("Brakuje ilosci punktow!"),
    };

    let ilosc_punktow = match druga_liczba.parse::<i32>(){
        Ok(liczba) => liczba,
        Err(_) => panic!("Niepoprawna liczba punktow!"),
    };


    println!(" Wymiar --- {} \n liczba punktow --- {}", ilosc_wymiarow, ilosc_punktow);



    let mut punkty: Vec<kd_drzewo::Punkt> = Vec::new();

    

    for _ in 0..ilosc_punktow {

        let mut tekst_z_terminala = String::new();

        io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

        let mut kawalki = tekst_z_terminala.split_whitespace();

        let punkt_x = match kawalki.next() {
            Some(tekst) => tekst,
            None => panic!("blad podczas punktu x"),
        };
        let x = match punkt_x.parse::<i64>() {
            Ok(liczba) => liczba,
            Err(_) => panic!("blad podczas punktu x"),
        };
        


        let punkt_y = match kawalki.next() {
            Some(tekst) => tekst,
            None => panic!("blad podczas punktu x"),
        };
        let y = match punkt_y.parse::<i64>() {
            Ok(liczba) => liczba,
            Err(_) => panic!("blad podczas punktu x"),
        };     

        punkty.push(kd_drzewo::Punkt{ x, y });

        println!("dodano punkty ({},{})", x, y);
    }

    



    

    let mut tekst_z_terminala = String::new();

    io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

    let mut polecenia = tekst_z_terminala.split_whitespace();


    let polecenia = match polecenia.next() {
        Some(tekst) => tekst,
        None => panic!("Blad podczas ilosci komend"),
    };

    let ilosc_polecen = match polecenia.parse::<i64>(){
        Ok(liczba) => liczba,
        Err(_) => panic!("Blad podczas parsowania na i64 ilosci komend"),
    };








    // wczytujemy polecenia

    for _ in 0..ilosc_polecen {


        let mut tekst_z_terminala = String::new();

        io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

        let mut kawalki = tekst_z_terminala.split_whitespace();


        let komenda = match kawalki.next(){
            Some(tekst) => tekst,
            None => panic!("Pusta linia nie ma komendy"),
        };

    }



}



