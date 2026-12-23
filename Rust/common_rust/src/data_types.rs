pub fn _datatype() {
    // Originally I wasn't intending this to be here cuz I already know about data types,
    // but after reading just a bittttt about the types, I changed my mind.

    // Integers!

    // here we have integer examples, one without explicit signing and one with it.
    // Integers without explicit signing; Rust automatically sign them to the default — i32.
    let _integer1 = 6;
    let _integer2: u32 = 6;

    // Integer have 2 main types: `i` — signed integer and `u` — unsigned integer.
    // explaining them would need me to learn a bit of memory and stuff, and i'm not doing that rn, so in TLDR!
    // Signed integers can be a negative numbers, while an unsigned integers can't. Its number starts from `i8`/`u8` - `i128`/`u128`.
    let _integer3: i32 = 7;
    let _integer4: u32 = 7;

    // floatings!
    
    // quite different from integers, float only have 2 type (as in... literal), being `f32` and `f64` (that's it).
    // Floats without explicit signing; Rust automatically sign them to the default — `f64`.
    let _float1: f32 = 2.0;
    let _float2: f64 = 3.0;

    // booleans!

    // pretty much the same like the floatings but the possible values are `true` or `false`.
    let _true = true;
    let _false = false;

    // you can also sign them explicitly (cuz like, they're booleans, it's either true or false, they have no default value)
    let _true_explicit: bool = true;
    let _false_explicit: bool = false;

    // chars!

    // quite different form strings, `char` is specified using single quotations mark.
    let _random_char = 'a';
    let _random_char_specified: char = 'b';

    // not only that, `char` are 4 bytes in size (I'm not explaining this), and they represents a Unicode scalar value,
    // which is more versatile than the usual ASCII.

    // NOTE: it has to be exactly one unicode value, if it has multiple, then it can't compile. This applies to emojis too,
    // If an emoji have two unicode value inside it, it won't compile. Check it via online tool, or use your own intuition.
    let _random_emoji = '🦀';
    let _random_japanese_hiragana = 'あ';
    let _random_korean_consonant = 'ㄱ';
    let _random_chinese_character = '三';
}

pub fn numerical_operation() {
    // numerical operations!

    // NOTE: different number types can't be put through a numerical operation without `as`!
    // for example integer3 + integer4 wouldn't compile. It must be all i32/u32 by changing it directly, or using as! like this:
    // integer3 + (integer4 as i32) / integer4 + (integer3 as u32)

    println!("\n here are numerical operation practice:");
    // addition
    let sum = 5 + 10;
    println!("the sum of the addition is {sum}");

    // subtraction
    let difference = 95.5 - 4.3;
    println!("the difference of the subtraction {difference}");

    // multiplication
    let product = 4 * 30;
    println!("the product of the multiplication {product}");

    // division
    let quotient = 56.7 / 32.2;
    println!("the quotient of the division {quotient}");
    let truncated = -5 / 3; // Results in -1
    println!("the truncated of the division {truncated}");

    // remainder
    let remainder = 43 % 5;
    println!("the remainder of the remainder {remainder}");
}

pub fn tuple() {
    // tuples!
    println!("\n here are tuple practice:");

    // here we have a tuple, A tuple is a way to group a value with variety in types, inside a single thing.
    // here we have an signed number, a float, and an unsigned number (a specified it, you can drop the `: (i32, f64, u8)` if you wanna).
    // we can bind the tuple to their respective values.
    let tup1: (i32, f64, u8) = (500, 4.5, 3);

    // then, we can get them out via pattern matching to destructure a tuple.
    // after we previously made the tuple up there, we use `let` to take the tuple and turn them into the variable we use, here, we have x, y, and z.
    // this is called "destructuring", cuz it breaks the tuples in three different variables.
    let (x, y, z) = tup1;

    // we then print the variable x, y, z, which will return 500, 4.5, and 3 respectively after it got destructured
    println!("the value of x after decontructing it is: {x}!");
    println!("the value of y after decontructing it is: {y}!");
    println!("the value of z after decontructing it is: {z}!");

    // but! that's not it. We can aslo access the element via period (.), and the index of each tuple.
    let tup2: (i32, f64, u8) = (500, 4.5, 3);

    // Tuples index starts at 0.
    let first_out_tuple = tup2.0;
    let second_out_tuple = tup2.1;
    let third_out_tuple = tup2.2;

    println!("\n this tuple here are accessed via its indices:");

    println!("the value of the first index is: {first_out_tuple}!");
    println!("the value of the second index is: {second_out_tuple}!");
    println!("the value of the third index is: {third_out_tuple}!");
}

pub fn array() {
    // arrays!
    println!("\n here are array practice:");

    // kinda similar like tuple, but! Unlike tuples, arrays can only contain one datatype inside it.
    // here we have integers inside an array.

    let _array1 = [1, 2, 3, 4, 5];

    // Arrays are useful when we want our data allocated on the stack, the same as the other types we have seen so far, rather than the heap.
    // (Will explain that after sometime).
    // Or when you want to ensure that you always have a fixed number of elements because arrays are not flexible, they can't grow or shrinks.

    // here we shadow our previous array wand specified things. The array must be a signed integer (`i32`), and they contain five elements (`;5`). 
    let _array1: [i32; 5] = [1, 2, 3, 4, 5];

    // we can get elements out of array via indexing them
    let first_out_array = _array1[0];
    let second_out_array = _array1[1];

    println!("the value of the first index is {first_out_array}");
    println!("the value of the first index is {second_out_array}");
}