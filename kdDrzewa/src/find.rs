use crate::kd_drzewo::{Punkt, Wezel};

pub fn find(korzen_poczatek: &Option<Box<Wezel>>, szukany_pkt:Punkt) -> bool{
    let mut korzen = korzen_poczatek;
    let mut glebokosc:i64 = 0;


    loop
    {
        match korzen
        {
            Some(wezel) => 
            {
                if wezel.punkt.x == szukany_pkt.x && wezel.punkt.y == szukany_pkt.y
                {
                    return true;
                }

                else if glebokosc % 2 == 0
                {
                    if (szukany_pkt.x, szukany_pkt.y) < (wezel.punkt.x, wezel.punkt.y)
                    {
                        korzen = &wezel.lewy;
                    }
                    else if (szukany_pkt.x, szukany_pkt.y) > (wezel.punkt.x, wezel.punkt.y)
                    {
                        korzen = &wezel.prawy
                    }
                    else
                    {
                        panic!("jakis blad podczas Find - rozdzielania pionowego")
                    }
                }

                else if glebokosc % 2 == 1
                {
                    if (szukany_pkt.y, szukany_pkt.x) > (wezel.punkt.y, wezel.punkt.x)
                    {
                        korzen = &wezel.prawy
                    }
                    else if (szukany_pkt.y, szukany_pkt.x) < (wezel.punkt.y, wezel.punkt.x)
                    {
                        korzen = &wezel.lewy
                    }
                    else
                    {
                        panic!("jakis blad podczas Find - rozdzielania poziomego")
                    }
                }

                else 
                {
                    panic!("Blad podczas obslugi find - szukania")
                }

                glebokosc += 1;
                
            }

            None => 
            {
                return false;
            }
        }
    }
}