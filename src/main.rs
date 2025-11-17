use base64::{engine::general_purpose, Engine};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde_json::Value;
use std::io::{self, Write};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::env;
use std::path::PathBuf;
use std::fs;


fn main() {
    println!("JWT CLI Tool");
    println!("1. Encode JWT");
    println!("2. Decode JWT");
    print!("Choose option (1/2): ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();

    match choice.trim() {
        "1" => encode_jwt(),
        "2" => decode_jwt(),
        _ => println!("Invalid option"),
    }
}

fn read_json_input(prompt: &str) -> String {
    println!("{}", prompt);
    println!("(Paste JSON and press Enter on empty line when done)");

    let mut input = String::new();
    let mut line = String::new();

    loop {
        line.clear();
        io::stdin().read_line(&mut line).unwrap();

        if line.trim().is_empty() {
            break;
        }

        input.push_str(&line);
    }

    input
}

fn encode_jwt() {
    let header_input = read_json_input("\nEnter header (JSON format):");
    let payload_input = read_json_input("\nEnter payload (JSON format):");

    println!("Enter secret (press Enter for none): ");
    let mut secret = String::new();
    io::stdin().read_line(&mut secret).unwrap();
    let secret = secret.trim();

    let header: Value = serde_json::from_str(&header_input).expect("Invalid header JSON");
    let payload: Value = serde_json::from_str(&payload_input).expect("Invalid payload JSON");

    let alg = header.get("alg").and_then(|v| v.as_str()).unwrap_or("HS256");
    let algorithm = match alg {
        "HS256" => Algorithm::HS256,
        "HS384" => Algorithm::HS384,
        "HS512" => Algorithm::HS512,
        _ => Algorithm::HS256,
    };

    let token = encode(
        &Header::new(algorithm),
        &payload,
        &EncodingKey::from_secret(secret.as_bytes()),
    ).expect("Failed to encode JWT");

    println!("\nGenerated JWT:\n{}", token);
}

fn decode_jwt() {
    println!("\nEnter JWT token: ");
    let mut token = String::new();
    io::stdin().read_line(&mut token).unwrap();
    let token = token.trim();

    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        println!("Invalid JWT format");
        return;
    }

    let header = general_purpose::URL_SAFE_NO_PAD.decode(parts[0]).unwrap();
    let payload = general_purpose::URL_SAFE_NO_PAD.decode(parts[1]).unwrap();

    println!("\nHeader: {}", String::from_utf8(header).unwrap());
    println!("Payload: {}", String::from_utf8(payload).unwrap());

    println!("\nAttempt signature brute-force? (y/n): ");
    let mut brute = String::new();
    io::stdin().read_line(&mut brute).unwrap();

    if brute.trim().to_lowercase() == "y" {
        brute_force_signature(token);
    }
}

fn brute_force_signature(token: &str) {
    println!("\nChoose brute-force method:");
    println!("1. Browse wordlist directory");
    println!("2. Enter custom wordlist path");
    print!("Choose option (1/2): ");
    io::stdout().flush().unwrap();

    let mut method = String::new();
    io::stdin().read_line(&mut method).unwrap();

    match method.trim() {
        "1" => brute_force_browse_wordlists(token),
        "2" => brute_force_wordlist(token),
        _ => println!("Invalid option"),
    }
}

fn brute_force_browse_wordlists(token: &str) {
    let wordlist_dir = "src/wordlists";

    let entries = match fs::read_dir(wordlist_dir) {
        Ok(entries) => entries,
        Err(e) => {
            println!("Error reading wordlist directory: {}", e);
            return;
        }
    };

    let mut files: Vec<String> = Vec::new();

    for entry in entries {
        if let Ok(entry) = entry {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    if let Some(filename) = entry.file_name().to_str() {
                        files.push(filename.to_string());
                    }
                }
            }
        }
    }

    if files.is_empty() {
        println!("No wordlist files found in {}", wordlist_dir);
        return;
    }

    println!("\nFound {} wordlist file(s):", files.len());
    for (i, file) in files.iter().enumerate() {
        println!("{}. {}", i + 1, file);
    }

    print!("\nSelect wordlist number (1-{}): ", files.len());
    io::stdout().flush().unwrap();

    let mut selection = String::new();
    io::stdin().read_line(&mut selection).unwrap();

    let index: usize = match selection.trim().parse::<usize>() {
        Ok(num) if num > 0 && num <= files.len() => num - 1,
        _ => {
            println!("Invalid selection");
            return;
        }
    };

    let selected_file = &files[index];
    let full_path = format!("{}/{}", wordlist_dir, selected_file);

    println!("\nUsing wordlist: {}", selected_file);
    brute_force_with_path(token, &full_path);
}

fn brute_force_with_path(token: &str, path: &str) {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            println!("Error opening file: {}", e);
            prompt_next_action(token);
            return;
        }
    };

    let found = perform_brute_force(token, file);
    display_result(found);
    prompt_next_action(token);
}


fn brute_force_wordlist(token: &str) {
    println!("\nEnter path to wordlist file: ");
    let mut path = String::new();
    io::stdin().read_line(&mut path).unwrap();
    let path = path.trim();

    let expanded_path = expand_home_path(path);

    let file = match File::open(&expanded_path) {
        Ok(f) => f,
        Err(e) => {
            println!("Error opening file: {}", e);
            prompt_next_action(token);
            return;
        }
    };

    let found = perform_brute_force(token, file);
    display_result(found);
    prompt_next_action(token);
}

fn expand_home_path(path: &str) -> PathBuf {
    if path.starts_with("~/") {
        match env::var("HOME") {
            Ok(home) => PathBuf::from(home).join(&path[2..]),
            Err(_) => PathBuf::from(path),
        }
    } else {
        PathBuf::from(path)
    }
}

fn perform_brute_force(token: &str, file: File) -> (bool, usize) {
    let reader = BufReader::new(file);
    let mut count = 0;
    let mut found = false;

    println!("Starting brute-force...\n");

    for line in reader.lines() {
        if let Ok(secret) = line {
            count += 1;
            if count % 1000 == 0 {
                print!("\rTried {} secrets...", count);
                io::stdout().flush().unwrap();
            }

            if try_secret(token, &secret) {
                println!("\n\nTotal attempts: {}", count);
                found = true;
                break;
            }
        }
    }

    (found, count)
}

fn display_result(result: (bool, usize)) {
    let (found, count) = result;
    if !found {
        println!("\n\nSecret not found after {} attempts.", count);
    }
}

fn prompt_next_action(token: &str) {
    loop {
        println!("\nWhat would you like to do?");
        println!("1. Try again with different wordlist");
        println!("2. Exit");
        print!("Choose option (1/2): ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => {
                brute_force_signature(token);
                break;
            }
            "2" => {
                println!("Exiting...");
                break;
            }
            _ => println!("Invalid option, please choose 1 or 2"),
        }
    }
}


fn try_secret(token: &str, secret: &str) -> bool {
    let algorithms = vec![Algorithm::HS256, Algorithm::HS384, Algorithm::HS512];

    for alg in algorithms {
        let mut validation = Validation::new(alg);
        validation.required_spec_claims.clear();
        validation.validate_exp = false;
        validation.validate_nbf = false;
        validation.validate_aud = false;
        validation.leeway = 0;

        if let Ok(_) = decode::<Value>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &validation,
        ) {
            println!("\n✓ Found secret: '{}' (Algorithm: {:?})", secret, alg);
            return true;
        }
    }
    false
}

