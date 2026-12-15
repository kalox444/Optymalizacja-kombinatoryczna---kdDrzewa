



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

    punkty_skopiowane_x.sort_by_key(|p| (p.x, p.y));

    punkty_skopiowane_y.sort_by_key(|p| (p.y, p.x));

    budowanie_drzewa(punkty_skopiowane_x, punkty_skopiowane_y, 0)


}


pub fn budowanie_drzewa( punkty_x: Vec<Punkt>, punkty_y: Vec<Punkt>, glebokosc: i64 ) -> Option<Box<Wezel>>{

    if punkty_x.is_empty() || punkty_y.is_empty() || punkty_x.len() != punkty_y.len()
    {
        return None;
    }


    let srodek = punkty_x.len() / 2;
    

    if glebokosc % 2 == 0{ // Cięcie pionow
        let mediana = punkty_x[srodek];


        let mut lewo_x = Vec::new();
        let mut prawo_x = Vec::new();
        let mut lewo_y = Vec::new();
        let mut prawo_y = Vec::new();

        for i in 0..srodek
        {
            lewo_x.push(punkty_x[i]);
        }
        for i in (srodek+1)..punkty_x.len()
        {
            prawo_x.push(punkty_x[i]);
        }

        for p in punkty_y
        {
            if p.x == mediana.x && p.y == mediana.y 
            {
                continue;
            }
            else if (p.x, p.y) < (mediana.x, mediana.y)
            {
                lewo_y.push(p);
            }
            else if (p.x, p.y) > (mediana.x, mediana.y)
            {
                prawo_y.push(p);
            }
            else
            {
                panic!("problem podczas dzielenia pionowego");
            }
        }

        Some(Box::new(Wezel { punkt: mediana, lewy: budowanie_drzewa(lewo_x, lewo_y, glebokosc + 1), prawy: budowanie_drzewa(prawo_x, prawo_y, glebokosc + 1)}))
        
        
    }
    
    else if glebokosc % 2 == 1{ // cięcie poziome
        let mediana = punkty_y[srodek];

        let mut dol_x = Vec::new();
        let mut gora_x = Vec::new();
        let mut dol_y = Vec::new();
        let mut gora_y = Vec::new();

        for i in 0..srodek
        {
            dol_y.push(punkty_y[i]);
        }

        for i in (srodek+1)..punkty_y.len()
        {
            gora_y.push(punkty_y[i]);
        }

        for p in punkty_x
        {
            if p.x == mediana.x && p.y == mediana.y
            {
                continue;
            }
            else if (p.y, p.x) < (mediana.y, mediana.x)
            {
                dol_x.push(p)
            }
            else if (p.y, p.x) > (mediana.y, mediana.x)
            {
                gora_x.push(p);
            }
            else
            {
                panic!("probem podczas dzielenia poziomego");
            }
        }
        Some(Box::new(Wezel { punkt: mediana, lewy: budowanie_drzewa(dol_x, dol_y, glebokosc + 1), prawy: budowanie_drzewa(gora_x, gora_y, glebokosc + 1)}))
    }
    else
    {
        panic!("jest blad z przekazanymi pkt")
    }
}




