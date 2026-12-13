



#[derive(Clone, Copy)]
pub struct Punkt{
    pub x: i64,
    pub y: i64,

}


pub struct Wezel{
    pub punkt: Punkt, 
    pub lewy: Option<Box<Wezel>>, // wezel lub none
    pub prawy: Option<Box<Wezel>>,
}



pub fn budowanie_drzewa(mut punkty: Vec<Punkt>, glebokosc: i64 ) -> Option<Box<Wezel>>{

    if punkty.is_empty(){
        return None;
    }

    if glebokosc % 2 == 0{
        punkty.sort_by_key(|p| p.x);
    }
    else if glebokosc % 2 == 1{
        punkty.sort_by_key(|p| p.y);
    }
    else{
        println!("blad podczas analizwania gleboksci");
    }

    let mediana:Punkt;


    let srodek = punkty.len() / 2;

    mediana = punkty[srodek];


    let mut lewa_strona:Vec<Punkt> = Vec::new();

    let mut prawa_strona:Vec<Punkt> = Vec::new();


    for i in 0..srodek{
        lewa_strona.push(punkty[i]);
    }

    for i in (srodek + 1)..punkty.len(){
        prawa_strona.push(punkty[i]);
    }


    Some(Box::new(Wezel { punkt: mediana, lewy: budowanie_drzewa(lewa_strona, glebokosc+1), prawy: budowanie_drzewa(prawa_strona, glebokosc +1 ) }))



}





