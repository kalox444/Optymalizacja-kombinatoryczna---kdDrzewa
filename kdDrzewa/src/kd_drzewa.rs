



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



pub fn budowanie_drzewa_funkcja_startowa(punkty: Vec<Punkt>) -> Option<Box<Wezel>> {
    let punkty_skopiowane = punkty.clone();

    let mut punkty_skopiowane_x = punkty_skopiowane.clone();
    let mut punkty_skopiowane_y = punkty_skopiowane.clone();

    punkty_skopiowane_x.sort_by_key(|p| p.x);

    punkty_skopiowane_y.sort_by_key(|p| p.y);

    budowanie_drzewa(punkty_skopiowane_x, punkty_skopiowane_y, 0)


}


pub fn budowanie_drzewa( punkty_x: Vec<Punkt>, punkty_y: Vec<Punkt>, glebokosc: i64 ) -> Option<Box<Wezel>>{

    if punkty_x.is_empty() || punkty_y.is_empty() || punkty_x.len() != punkty_y.len()
    {
        return None;
    }


    let srodek = punkty_x.len() / 2;

    let mediana:Punkt;

    let mut wektor_na_lewe_x: Vec<Punkt> = Vec::new();
    let mut wektor_na_lewe_y: Vec<Punkt> = Vec::new();

    let mut wektor_na_prawy_x: Vec<Punkt> = Vec::new();
    let mut wektor_na_prawy_y: Vec<Punkt> = Vec::new();
    

    if glebokosc % 2 == 0{ // Cięcie pionow
        mediana = punkty_x[srodek];

        for i in 0..srodek
        {
            wektor_na_lewe_x.push(punkty_x[i]);
        }
        for i in (srodek+1)..punkty_x.len()
        {
            wektor_na_prawy_x.push(punkty_x[i]);
        }

        for p in punkty_y
        {
            if p.x == mediana.x{
                continue;
            }
            else if p.x < mediana.x
            {
                wektor_na_lewe_y.push(p);
            }
            else if p.x > mediana.x
            {
                wektor_na_prawy_y.push(p);
            }
        }
    }
    else if glebokosc % 2 == 1{ // cięcie poziome
        mediana = punkty_y[srodek];

        for i in 0..srodek
        {
            wektor_na_lewe_y.push(punkty_y[i]);
        }

        for i in (srodek+1)..punkty_y.len()
        {
            wektor_na_prawy_y.push(punkty_y[i]);
        }

        for p in punkty_x
        {
            if p.y == mediana.y{
                continue;
            }
            else if p.y < mediana.y
            {
                wektor_na_lewe_x.push(p)
            }
            else if p.y > mediana.y
            {
                wektor_na_prawy_x.push(p);
            }
        }
    }
    else{
        panic!("jest blad z przekazanymi")
    }
   

    Some(Box::new(Wezel { punkt: mediana, lewy: budowanie_drzewa(wektor_na_lewe_x, wektor_na_lewe_y, glebokosc+1), prawy: budowanie_drzewa(wektor_na_prawy_x, wektor_na_prawy_y, glebokosc +1 ) }))



}





