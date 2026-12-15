
use crate::kd_drzewo::{Punkt, Wezel};



pub fn czy_punkt_w_prostokacie(szukany_punkt:Punkt, a1:i64, b1:i64, a2:i64, b2:i64) -> bool
{
    if szukany_punkt.x >= a1 && szukany_punkt.x <=b1 && szukany_punkt.y >= a2 && szukany_punkt.y <= b2
    {
        return true;
    }
    else
    {
        return false;
    }
}

pub fn range_przed_wywolaniem(korzen: &Option<Box<Wezel>>, a1:i64, b1:i64, a2:i64, b2:i64) -> Vec<Punkt>
{
    let mut znalezione  = Vec::<Punkt>::new();
    prawdziwy_range(korzen, a1, b1, a2, b2, 0, &mut znalezione);
    znalezione.sort_by_key(|p| (p.x, p.y));
    znalezione
}



fn prawdziwy_range(korzen: &Option<Box<Wezel>>, a1:i64, b1:i64, a2:i64, b2:i64, glebokosc:u64, znalezione: &mut Vec<Punkt>) 
{
    match korzen
    {
        Some(wezel) =>
        {
            if czy_punkt_w_prostokacie(wezel.punkt, a1, b1, a2, b2) == true
            {
                znalezione.push(wezel.punkt); 
            }
            if glebokosc % 2 == 0
            {
                if a1 <= wezel.punkt.x
                {
                    prawdziwy_range(&wezel.lewy, a1, b1, a2, b2, glebokosc + 1, znalezione);
                }
                if b1 >= wezel.punkt.x
                {
                    prawdziwy_range(&wezel.prawy, a1, b1, a2, b2, glebokosc + 1, znalezione);
                }
            }
            else if glebokosc % 2 == 1
            {
                if a2 <= wezel.punkt.y
                {
                    prawdziwy_range(&wezel.lewy, a1, b1, a2, b2, glebokosc + 1, znalezione);
                }
                if b2 >= wezel.punkt.y
                {
                    prawdziwy_range(&wezel.prawy, a1, b1, a2, b2, glebokosc + 1, znalezione);
                }
            }
            else
            {
                panic!("blad glebokosci w range");
            }

        }

        None => 
        {
            return;
        }
    }
}