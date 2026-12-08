
use keytap::{EventKind, Key, Tap};
mod thing;
use thing::Sequence;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tap = Tap::new()?;
    let test : Sequence = Sequence {
        name : "Konami Code".to_string(),
        input_string : "UUDDLRLR".to_string()
    };
    println!("Name: {}", test.name);
    println!("{}\n", test.to_string());
    let keys = test.to_keys();
    for key in keys {
        let event = tap.recv().unwrap();
        match event.kind {
            EventKind::KeyDown(key) => println!("Hello World"),
            _ => {}
        }
  
    }
    
    
    // for event in tap.iter() {
    //     match event.kind {
    //         EventKind::KeyDown(Key::ArrowRight) => println!("Hello World"),
    //         _ => {}
    //     }
    // }
    
    
    Ok(())
}