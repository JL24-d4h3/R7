fn main() {
    println!("Ingrese el texto a validar:");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    let mut stack = Vec::new();
    let mut is_valid = true;

    for c in input.trim().chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),

            ')' => if stack.pop() != Some('(') { is_valid = false; break; },
            ']' => if stack.pop() != Some('[') { is_valid = false; break; },
            '}' => if stack.pop() != Some('{') { is_valid = false; break; },

            _ => continue,
        }
    }

    if is_valid && stack.is_empty() {
        println!("¡Texto validado perfectamente!");
    } else {
        println!("La expresión no es válida.");
    }
}