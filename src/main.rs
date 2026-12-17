use std::env;
use std::path::Path;
use std::fs::File;
use std::io::Write;
use image::{DynamicImage, ImageReader};

fn main() {
    println!("Starting ascii gen");
    let args: Vec<String> = env::args().collect();


    if args.len() < 2 {
        println!("No args found, program ended");
        return 
    }

    let current_dir = env::current_dir(); 

    
    if !current_dir.is_ok() {
        return
    }

    let file_path = Path::new(&current_dir.unwrap()).join(&args[1]);
    println!("Image to asciied is {}", file_path.display());



    if file_path.is_file() {
        println!("File found !");
   
        let img_result = ImageReader::open(file_path).expect("Can't open image").decode();

        if img_result.is_err() {
            return
        }

        let img = img_result.unwrap();
        
        let width = img.width();
        let mut width_aimed = width.clone();
        
        if args.len() >= 3 && let parsed = args[3].parse::<u32>() && parsed.is_ok()  {
            width_aimed = parsed.unwrap();
        }

        println!("Width : {}, width aimed : {}", width, width_aimed);

        // Parse image into list of char
        let list_pixels = parse_img(img, width_aimed);

        // Write to file
        write_to_file(list_pixels, width_aimed);

    }

    return 
}

fn write_to_file(list:Vec<char>, width_aimed:u32) {
    let mut file = File::create("test.txt").unwrap();
        
    let mut n = 0;
    let mut temp = String::from("");
    for pixel in list {


        if n % width_aimed == 0 {
            temp.push('\n');
            let _ = write!(file, "{}", temp);
            temp.clear();
        }

        temp.push(pixel);


        n = n+1;
    }
}

fn parse_img(img:DynamicImage, _width_aimed:u32) -> Vec<char> {
    
    let rgb_img = img.into_rgb8();

    let mut index = 0;
    let mut iter = rgb_img.iter();
    let mut tempc = 0;

    // let symbols_simple = [' ', '.', '-', ':', '*', ';', '!', '/', '?', '%', '#', '$', '@'];
    let symbols = [' ', '.', '^', '"', ',', ':', ';', 'I', 'l', '!', 'i', '>', '<', '~', '+', '_', '-', '?', ']', '[', '}', '{', '1', ')', '(', '|', '\\', '/', 't', 'f', 'j', 'r', 'x', 'n', 'u', 'v', 'c', 'z', 'X', 'Y', 'U', 'J', 'C', 'L', 'Q', '0', 'O', 'Z', 'm', 'w', 'q', 'p', 'd', 'b', 'k', 'h', 'a', 'o', '*', '#', 'M', 'W', '&', '8', '%', 'B', '@', '$'];

    let mut list = Vec::new();

    while let pixel = iter.next() && !pixel.is_none() {
        index = index + 1;

        tempc = tempc + (*pixel.unwrap() as i16);

        if index % 3 == 0 {

            let avg_color =(tempc as f32)/3.0;
            let level = avg_color / 255.0;

            let level_on_symbol_scale = level * ((symbols.len() - 1) as f32);
            let index_scale = level_on_symbol_scale.round() as usize;

            list.push(symbols[index_scale]);

            tempc = 0;
        } 

    }

    return list
}

fn parse_and_resize(img:DynamicImage, width_aimed:u32) {
    
    let width = img.width();
    let height = img.height();
    let aspect = width / height;

    let diff_width = width / width_aimed;
    let height_aimed = (width_aimed * height) / width; 
    let diff_height = height / height_aimed;


    let is_landscape;
    if width > height {
        is_landscape = true;
    } else {
        is_landscape = false;
    }
    


    let rgb_img = img.into_rgb8();
        
    let mut index = 0;
    let mut iter = rgb_img.iter();

    let mut list = Vec::new();

    let mut pixel:Vec<u8> = Vec::new();
    while let data = iter.next() && data.is_none() {
        index = index + 1;

        pixel.push(*data.unwrap());

        if index % 3 == 0 {

            // ?

            list.push("pixel");

            pixel.clear();
        } 

    }


}