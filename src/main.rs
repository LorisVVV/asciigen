use std::env;
use std::path::Path;
use std::fs::File;
use std::io::Write;
use image::{DynamicImage, GenericImageView, ImageReader, Pixel};

fn main() {
    // Greeting user cause we not monster
    println!("Starting ascii gen");
    // Get arguments
    let args: Vec<String> = env::args().collect();

    // Check is user forgot the image
    if args.len() < 2 {
        println!("No args found, program ended");
        return 
    }

    // Get the current dir
    let current_dir = env::current_dir(); 

    if !current_dir.is_ok() {
        return
    }

    // Retrieve file path
    let file_path = Path::new(&current_dir.unwrap()).join(&args[1]);
    println!("Image to asciied is {}", file_path.display());

    // If user pointed to a real file
    if file_path.is_file() {
        println!("File found !");
   
        // Open image
        let img_result = ImageReader::open(file_path).expect("Can't open image").decode();

        // If error while opening the image we stop the program
        if img_result.is_err() {
            return
        }

        let img = img_result.unwrap();

        // Retreive width
        let width = img.width();

        // Get width aimed, if not indicate by user it will be the width of the image
        let mut width_aimed = width.clone();
        if args.len() >= 3 && let parsed = args[2].parse::<u32>() && parsed.is_ok()  {
            width_aimed = parsed.unwrap();
        }

        println!("Width : {}, width aimed : {}", width, width_aimed);

        // let test = img.get_pixel(2, 2).0;

        // let test2 = test.to_vec();
        // for i in 0..test2.len()-1 {
        // println!("{}", test2.get(i).unwrap());
        // }

        // Parse image into list of char
        let list_pixels = parse_and_resize(img, width_aimed);

        let mut list_of_symbols = Vec::new();

        for pixel in list_pixels {
            list_of_symbols.push(to_ascii(pixel));
        }

        // Write to file
        write_to_file(list_of_symbols, width_aimed);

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

// Take a pixel and return an ascii symbol
fn to_ascii(pixel:[u8;3]) -> char {

    let mut sum = 0;

    // For each color TODO : What to do with alpha
    for color in pixel {
        sum += color as u32;
    }

    let avg_color =(sum as u32)/3;
    let clamped = avg_color / 255;

    let symbols = [' ', '.', '^', '"', ',', ':', ';', 'I', 'l', '!', 'i', '>', '<', '~', '+', '_', '-', '?', ']', '[', '}', '{', '1', ')', '(', '|', '\\', '/', 't', 'f', 'j', 'r', 'x', 'n', 'u', 'v', 'c', 'z', 'X', 'Y', 'U', 'J', 'C', 'L', 'Q', '0', 'O', 'Z', 'm', 'w', 'q', 'p', 'd', 'b', 'k', 'h', 'a', 'o', '*', '#', 'M', 'W', '&', '8', '%', 'B', '@', '$'];
    let index_scale = (clamped * ((symbols.len() - 1) as u32)) as usize;

    return symbols[index_scale]
}

fn parse_and_resize(img:DynamicImage, width_aimed:u32) -> Vec<[u8; 3]> {
    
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
    
    // for each index of the aimed height and width of image we gonna find the right pixel
    let mut list = Vec::new();
    for h in 0..height_aimed {
        for w in 0..width_aimed {
            
            // Retrieve position in the normal file
            let og_h = h * diff_height;
            let og_w = w * diff_width;

            // Scrap pixel in rgb
            let pixel= img.get_pixel(og_w, og_h).0; // Tested
            let mut r = *pixel.get(0).unwrap() as u32;
            let mut g = *pixel.get(1).unwrap() as u32;
            let mut b = *pixel.get(2).unwrap() as u32;


            let mut new_pixel: [u32; 3] = [0,0,0];

            // Problem diff is equal 1 if wanted and base is the same
            for hi in 0..diff_height {
                for wi in 0..diff_width {
                    println!("top");
                    // Get pixel in image
                    let merge_px = img.get_pixel(og_w + (wi - (wi/2)), og_h+ (hi - (hi/2))).0; // test math

                    // Scrap rgb
                    r += *merge_px.get(0).unwrap() as u32;
                    g += *merge_px.get(1).unwrap() as u32;
                    b += *merge_px.get(2).unwrap() as u32;

                    // Add to the pixel
                    new_pixel = [new_pixel[0] +r, new_pixel[1] +g, new_pixel[2] +b];
                }
            }

            // Do an average of each color
            let divider = diff_height*diff_width;
            new_pixel = [new_pixel[0] /divider, new_pixel[1] /divider, new_pixel[2] /divider];

            // Push in list
            list.push([new_pixel[0]as u8, new_pixel[1]as u8, new_pixel[2]as u8]);
        }
    }
    



    // let rgb_img = img.into_rgb8();
        
    // let mut index = 0;
    // let mut iter = rgb_img.iter();

    // let mut list = Vec::new();

    // // Pixel is a temp to push the three values in it
    // let mut pixel:Vec<u8> = Vec::new();
    // while let data = iter.next() && data.is_none() {
    //     index = index + 1;

    //     pixel.push(*data.unwrap());

    //     if index % 3 == 0 {

    //         // ?

    //         list.push(pixel.clone());

    //         pixel.clear();
    //     } 

    // }

    return list;
}