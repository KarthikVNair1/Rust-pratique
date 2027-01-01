pub fn reverse(input: &str) -> String {
   
let mut rev=String::new();
    
for ch in input.chars().rev(){
    rev.push(ch);
}
    rev
}
