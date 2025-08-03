use colored::*;
use std::time::{SystemTime, UNIX_EPOCH};
use rand::Rng;

pub fn display_welcome() {
    clear_screen();
    
    let sierpinski_art = r#"
    ╔═══════════════════════════════════════════════════════════════════════════════╗
    ║                                                                               ║
    ║                        🔺 THE SIERPINSKI PROTOCOL 🔺                         ║
    ║                                                                               ║
    ║                          ▲                                                   ║
    ║                         ▲ ▲                                                  ║
    ║                        ▲   ▲                                                 ║
    ║                       ▲ ▲ ▲ ▲                                                ║
    ║                      ▲       ▲                                               ║
    ║                     ▲ ▲     ▲ ▲                                              ║
    ║                    ▲   ▲   ▲   ▲                                             ║
    ║                   ▲ ▲ ▲ ▲ ▲ ▲ ▲ ▲                                            ║
    ║                                                                               ║
    ║                    "Fractal Blockchain Technology"                           ║
    ║                                                                               ║
    ╚═══════════════════════════════════════════════════════════════════════════════╝
    "#;
    
    println!("{}", sierpinski_art.bright_cyan());
    
    let greeting = get_time_based_greeting();
    println!("\n{}", greeting.bright_yellow().bold());
    
    println!("\n{}", "Welcome to the Sierpinski Protocol - where mathematics meets blockchain!".bright_green());
    println!("{}", "Powered by fractal consensus and infinite scalability.".bright_white());
    
    let fun_fact = get_random_fun_fact();
    println!("\n💡 {}: {}", "Fun Fact".bright_blue().bold(), fun_fact.italic());
    
    println!("\n{}", "Type 'help' for available commands or 'quickstart' for a guided tour!".bright_magenta());
    println!("{}", "═".repeat(80).bright_cyan());
}

pub fn get_time_based_greeting() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let hour = (now / 3600) % 24;
    
    match hour {
        5..=11 => "Good morning, fractal explorer! ☀️",
        12..=17 => "Good afternoon, blockchain pioneer! 🌤️",
        18..=21 => "Good evening, crypto enthusiast! 🌅",
        _ => "Good night, digital architect! 🌙",
    }.to_string()
}

pub fn get_random_fun_fact() -> String {
    let facts = vec![
        "The Sierpinski triangle is a fractal with exactly 1.585 dimensions!",
        "Waclainium is named after the mathematical beauty of infinite recursion.",
        "Each block in our protocol can spawn exactly 3 child blocks, creating perfect fractals.",
        "The FractalHash algorithm ensures mathematical elegance in consensus.",
        "Our protocol can theoretically scale to infinite transactions per second!",
        "The Sierpinski triangle appears naturally in Pascal's triangle modulo 2.",
        "Fractal geometry was first described by Benoit Mandelbrot in 1982.",
        "The protocol's branching factor of 3 creates optimal network topology.",
    ];
    
    let mut rng = rand::thread_rng();
    facts[rng.gen_range(0..facts.len())].to_string()
}

pub fn display_quickstart() {
    clear_screen();
    
    println!("{}", "🚀 SIERPINSKI PROTOCOL QUICKSTART GUIDE 🚀".bright_cyan().bold());
    println!("{}", "═".repeat(50).bright_cyan());
    
    let steps = vec![
        ("1️⃣", "Create Wallet", "create_wallet", "Generate your first Waclainium wallet"),
        ("2️⃣", "Start Node", "start_node", "Join the Sierpinski network"),
        ("3️⃣", "Check Balance", "get_balance", "View your Waclainium holdings"),
        ("4️⃣", "Send WACM", "send_wacm <recipient> <amount> <fee>", "Transfer Waclainium to others"),
        ("5️⃣", "View Ledger", "view_ledger", "Explore the fractal blockchain"),
        ("6️⃣", "Start Mining", "mine", "Begin mining new fractal blocks"),
    ];
    
    for (num, title, command, description) in steps {
        println!("\n{} {}", num, title.bright_yellow().bold());
        println!("   Command: {}", command.bright_green());
        println!("   {}", description.bright_white());
    }
    
    println!("\n{}", "💎 Pro Tips:".bright_blue().bold());
    println!("   • Use 'help' to see all available commands");
    println!("   • Save your wallet with 'save_wallet <path> <password>'");
    println!("   • Try the mining TUI with 'mine_tui' for a visual experience");
    println!("   • Explore the fractal with 'explorer' command");
    
    println!("\n{}", "Ready to explore the infinite? Let's begin! 🌟".bright_magenta().bold());
    println!("{}", "═".repeat(50).bright_cyan());
}

pub fn display_easter_egg() {
    clear_screen();
    
    let secret_art = r#"
    🎉 CONGRATULATIONS! YOU FOUND THE SECRET! 🎉
    
         ╔══════════════════════════════════════╗
         ║                                      ║
         ║    🔮 THE FRACTAL PROPHECY 🔮        ║
         ║                                      ║
         ║  "In the infinite recursion of       ║
         ║   triangles, lies the secret to      ║
         ║   unlimited scalability..."          ║
         ║                                      ║
         ║       - Sierpinski, 1915             ║
         ║                                      ║
         ║  You have unlocked the hidden        ║
         ║  knowledge of fractal consensus!     ║
         ║                                      ║
         ║  🎁 REWARD: 1000 WACM BONUS! 🎁      ║
         ║                                      ║
         ╚══════════════════════════════════════╝
    
    🌟 Special Easter Egg Features Unlocked:
    • Fractal visualization mode
    • Advanced mining algorithms
    • Secret developer commands
    • Exclusive Sierpinski NFTs
    
    "#;
    
    println!("{}", secret_art.bright_magenta().bold());
    
    let sparkles = "✨".repeat(20);
    println!("{}", sparkles.bright_yellow());
    
    println!("\n{}", "You are now part of the Sierpinski Elite! 👑".bright_gold().bold());
    println!("{}", "Share this secret with other fractal enthusiasts...".bright_cyan().italic());
    
    println!("\n{}", "Press any key to return to the protocol...".bright_white());
}

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

pub fn display_mining_start() {
    println!("\n{}", "⛏️  MINING INITIATED ⛏️".bright_yellow().bold());
    println!("{}", "Searching for fractal patterns in the mathematical void...".bright_cyan());
    println!("{}", "🔍 Calculating FractalHash with quantum precision...".bright_green());
}

pub fn display_block_found(hash: &str, nonce: u64) {
    println!("\n{}", "🎉 BLOCK FOUND! 🎉".bright_green().bold());
    println!("💎 Hash: {}", hash.bright_cyan());
    println!("🔢 Nonce: {}", nonce.to_string().bright_yellow());
    println!("{}", "Broadcasting to the Sierpinski network...".bright_magenta());
}

