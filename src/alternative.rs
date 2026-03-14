fn alternative() {
    println!("Ingrese el texto a validar");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    let input = input.trim().to_string();

    let characters: Vec<char> = input.chars().collect();

    let mut filtered_characters = characters
        .iter()
        .filter(|&c| *c == '{' || *c == '[' || *c == '(' || *c == '}' || *c == ']' || *c == ')')
        .collect::<Vec<&char>>();

    let length = filtered_characters.len();

    if !filtered_characters.is_empty() {
        if length % 2 == 0 {

            let mut position_key_left = 0;
            let mut position_bracket_left = 0;
            let mut position_parenthesis_left = 0;

            let mut position_key_right = 0;
            let mut position_bracket_right = 0;
            let mut position_parenthesis_right = 0;

            let mut iteration = 0;

            while iteration < filtered_characters.len() {

                let i = filtered_characters[iteration];

                match i {
                    '{' => position_key_left = iteration,
                    '[' => position_bracket_left = iteration,
                    '(' => position_parenthesis_left = iteration,
                    ')' => position_parenthesis_right = iteration,
                    ']' => position_bracket_right = iteration,
                    '}' => position_key_right = iteration,
                    _ => {}
                }

                if position_key_left + 1 == position_key_right && *i == '}' {
                    filtered_characters.drain(position_key_left..=position_key_right);
                    iteration = 0;
                    position_key_left = 0;
                    position_key_right = 0;
                    continue;
                }

                if position_bracket_left + 1 == position_bracket_right && *i == ']' {
                    filtered_characters.drain(position_bracket_left..=position_bracket_right);
                    iteration = 0;
                    position_bracket_left = 0;
                    position_bracket_right = 0;
                    continue;
                }

                if position_parenthesis_left + 1 == position_parenthesis_right && *i == ')'{
                    filtered_characters.drain(position_parenthesis_left..=position_parenthesis_right);
                    iteration = 0;
                    position_parenthesis_left = 0;
                    position_parenthesis_right = 0;
                    continue;
                }

                iteration += 1;
            }

            if filtered_characters.is_empty() {
                println!("Se ha validado el texto ingresado");
            } else {
                println!("La expresión no es válida. Asegúrese de que las llaves, corchetes o paréntesis se cierren correctamente");
            }

        } else {
            println!("La expresión no es válida. Asegúrese de que las llaves, corchetes o paréntesis se cierren correctamente");
        }
    }
}
