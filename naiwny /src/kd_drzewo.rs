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


pub fn range_wersja_naiwna(punkty: &Vec<Punkt>, a1: i64, a2: i64, b1: i64, b2: i64) -> Vec<Punkt>{
    let mut wynik = Vec::new();
    for p in punkty{
        if p.x >= a1 && p.x <= a2 && p.y >= b1 && p.y <= b2{ 
            wynik.push(Punkt{x:p.x, y:p.y});
        }
    }
    return wynik;
}





pub fn nn_wersja_naiwna(punkty: &Vec<Punkt>, x:i64, y:i64) -> Option<Punkt>{

    if punkty.is_empty() {
        return None;
    }








}

