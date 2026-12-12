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

    println!("Podaj wspolrzedne X Y punktu");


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

    



    println!("podaj ilosc komend");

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








    println!("Komendy to FIND, RANGE, NN");


    // wczytujemy polecenia

    for _ in 0..ilosc_polecen {


        let mut tekst_z_terminala = String::new();

        io::stdin().read_line(&mut tekst_z_terminala).expect("blad podczas wczytywania tekstu z terminala");

        let mut kawalki = tekst_z_terminala.split_whitespace();


        let komenda = match kawalki.next(){
            Some(tekst) => tekst,
            None => panic!("Pusta linia nie ma komendy"),
        };


        match komenda {
            "FIND" => {
                let liczba_x = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak X w find"),
                };

                let x = match liczba_x.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba X w find"),

                };





                let liczba_y = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak Y w find"),
                };

                let y = match liczba_y.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba Y w find"),

                };


                if kd_drzewo::find_wersja_naiwna(&punkty, x, y){
                    println!("YES")

                }
                else{
                    println!("NO")
                }
            }



            "RANGE" => {

                let liczba_a1 = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak X w find"),
                };

                let a1 = match liczba_a1.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba X w find"),

                };

                let liczba_b1 = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak Y w find"),
                };

                let b1 = match liczba_b1.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba Y w find"),

                };


                let liczba_a2 = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak X w find"),
                };
                let a2 = match liczba_a2.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba X w find"),

                };

                let liczba_b2 = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak Y w find"),
                };

                let b2 = match liczba_b2.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba Y w find"),

                };


                let wynik = kd_drzewo::range_wersja_naiwna(&punkty, a1, b1, a2, b2);

                println!("{}", wynik.len());

                for w in wynik {
                    println!("{} {}", w.x, w.y);
                }
                // jezeli brak to piszemy ze 0 pkt






            }

            "NN" =>{
                
                 let liczba_x = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak X w find"),
                };

                let x = match liczba_x.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba X w find"),

                };





                let liczba_y = match kawalki.next(){
                    Some(tekst) => tekst,
                    None => panic!("brak Y w find"),
                };

                let y = match liczba_y.parse::<i64>(){
                    Ok(liczba) => liczba,
                    Err(_) => panic!("bledna liczba Y w find"),

                };

                if punkty.is_empty() {
                    println!("EMPTY");
                } 
                else {
                    let najblizszy = kd_drzewo::nn_wersja_naiwna(&punkty, x, y);
                    println!("{} {}", najblizszy.x, najblizszy.y);
                }

            }

            _ => panic!("Nieznana komenda {}", komenda)
        }

    }



}



