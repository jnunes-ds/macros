use std::fs;
use std::io::Error;
use serde::{Deserialize, Serialize};
use serde_json;

macro_rules! cria_struct {
    ($nome: ident { $($campo:ident: $tipo:ty),* $(,)? }) => {
        #[derive(Debug, Serialize, Deserialize)]
        struct $nome {
            $($campo: $tipo),*
        }
    };
}

cria_struct! {
    Cliente { id: u32, nome: String, cpf: String }
}

fn main() -> Result<(), Error> {
    let data = fs::read_to_string("clientes.json").expect("Falha ao ler arquivo");

    let clientes: Vec<Cliente> = serde_json::from_str(&data)?;
    
    for cliente in clientes {
        println!("{:?}", cliente);
    }
    
    Ok(())
}