// macro_rules! diz_ola {
//     () => {
//         println!("Olá, mundo!");
//     };
// }
//
// fn main() {
//     diz_ola!();
// }

trait ExemploTrait {
    fn metodo_exemplo(&self);
}

macro_rules! implementa_trait {
    ($t:ty) => {
        impl ExemploTrait for $t {
            fn metodo_exemplo(&self) {
                println!("Método exemplo implementado para {:?}", self);
            }

        }
    };
}

#[derive(Debug)]
struct MinhaStruct;

implementa_trait!(MinhaStruct);

fn main() {
    let minha_instancia = MinhaStruct;
    minha_instancia.metodo_exemplo();
}