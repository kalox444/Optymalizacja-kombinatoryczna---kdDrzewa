

pub struct Punkt{
    pub x: i64,
    pub y: i64,

}


pub struct Wezel{
    pub punkt: Punkt, 
    pub lewy: Option<Box<Wezel>>, // wezel lub none
    pub prawy: Option<Box<Wezel>>,
}







