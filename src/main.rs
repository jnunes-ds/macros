macro_rules! implementa_metodos {
    ($struct:ident, $($metodo:ident),*) => {
        impl $struct {
            $(
                fn $metodo(&self) {
                    println!("{}::{} foi chamado", stringify!($struct), stringify!($metodo));
                }
            )*
        }
    };
}

struct ExemploStruct;

implementa_metodos!(ExemploStruct, metodo1, metodo2);

fn main() {
    let exemplo = ExemploStruct;
    
    exemplo.metodo1();
    exemplo.metodo2();

}