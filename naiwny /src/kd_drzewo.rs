pub struct Punkt {
    pub x: i64,
    pub y: i64,
}



pub fn find_wersja_naiwna(punkty: &Vec<Punkt>, x:i64, y:i64) -> bool{
    for p in punkty{
        if p.x == x && p.y == y{
            return true;
        }
    }
    return false;
}


pub fn range_wersja_naiwna(punkty: &Vec<Punkt>, a1: i64, b1: i64, a2: i64, b2: i64) -> Vec<Punkt>{
    let mut wynik = Vec::new();
    for p in punkty{
        if p.x >= a1 && p.x <= b1 && p.y >= a2 && p.y <= b2{ 
            wynik.push(Punkt{x:p.x, y:p.y});
        }
    }
    wynik.sort_by_key(|p| (p.x, p.y));
    return wynik;
}





pub fn nn_wersja_naiwna(punkty: &Vec<Punkt>, x:i64, y:i64) -> Punkt{


    let mut pierwszy_x = punkty[0].x;
    let mut pierwszy_y = punkty[0].y;
    let mut pierwszy_kwadrat_odlegkosci = (pierwszy_x - x) * (pierwszy_x - x) + (pierwszy_y - y) * (pierwszy_y - y);


    for p in punkty {
        let aktualny_kwadrat = (p.x - x) * (p.x - x) + (p.y - y) * (p.y - y);

        if aktualny_kwadrat < pierwszy_kwadrat_odlegkosci {
            pierwszy_kwadrat_odlegkosci = aktualny_kwadrat;
            pierwszy_x = p.x;
            pierwszy_y = p.y;
        } 
        else if aktualny_kwadrat == pierwszy_kwadrat_odlegkosci && p.x < pierwszy_x{
                pierwszy_x = p.x;
                pierwszy_y = p.y;
        }
         
        else if aktualny_kwadrat == pierwszy_kwadrat_odlegkosci && p.x == pierwszy_x && p.y < pierwszy_y {
            pierwszy_x = p.x;
            pierwszy_y = p.y;
        }
    }

    return Punkt {
        x: pierwszy_x,
        y: pierwszy_y,
    };
}

