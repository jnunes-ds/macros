
macro_rules! cria_structs {
    ($nome:ident) => {
        #[derive(Debug)]
        struct $nome;
    };
    ($nome:ident, $campo1:ident: $tipo1:ty) => {
        #[derive(Debug)]
        struct $nome {
            $campo1: $tipo1,
        }
    };
    ($nome:ident, $campo1:ident: $tipo1:ty, $campo2:ident: $tipo2:ty) => {
        #[derive(Debug)]
        struct $nome {
            $campo1: $tipo1,
            $campo2: $tipo2,
        }
    }
}

cria_structs!(Vazia);

cria_structs!(UmCampo, campo1: u32);

cria_structs!(DoisCampos, campo1: u32, campo2: String);


fn main() {
    let vazia = Vazia;
    let um_campo = UmCampo { campo1: 4 };
    let dois_campos = DoisCampos { campo1: 4, campo2: String::from("teste") };

    println!("Vazia: {:?}", vazia);
    println!("Um campo: {:?}", um_campo);
    println!("Dois campos: {:?}", dois_campos);
}