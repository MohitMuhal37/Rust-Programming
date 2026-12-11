fn main() {
    let mut s = String::new();
    let data = "Initial Content";
    s = data.to_string();
    println!("{} ",s);

    // can write multiple strings
    let _hello = String::from("عليكم السالم");
    let _hello = String::from("Dobrý den");
    let _hello = String::from("Hello");
    let _hello = String::from("וםֹלָׁש");
    let hello = String::from("नमस्ते");
    for h in hello.chars() {
             println!("hello = {h}");
    }
    let _hello = String::from("こんにちは");
    let _hello = String::from("안녕하세요");
    let _hello = String::from("你好");
    let _hello = String::from("Olá");
    let _hello = String::from("Здравствуйте");
    let _hello = String::from("Hola");

    for c in "max".chars() {
        println!("{}",c);
    }
    for c in "maxz".bytes() {
        println!("{}",c);
    }
}
