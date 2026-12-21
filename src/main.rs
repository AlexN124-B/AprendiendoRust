fn main() {
    let num1: i64 = 10;
    let num2: i64 = 15;
    // Se pasan los parámetros como en todos los lenguajes
    let num3: i64 = pasarParametros(num1, num2);
    println!("{}", num3);
}

fn prueba() {
    // Numeros enteros con 128 bits
    let tumami: i128 = 15000000000000000;
    // Numeros decimales con 64 bits (sobra trust me)
    let tumami2: f64 = 15000000000000000.00;
    // Texto inmutable
    let _saludo2 = "Hola, mundo";
    // Texto mutable
    let mut saludo = "a";
    // Esto es el print de toda la vida
    println!("{saludo} {tumami} {tumami2:.2}");
    // Un for de toda la vida nada mas que aqui no es el for de c# es mas el de python
    for i in 0..10 {
        // Esto funciona
        println!("{}", i + 1);
        // Así no
        // println!("{i + 1}");
    }
}
fn forAnidadoConLabel() {
    'bucle: for i in 0..10 {
        for j in 0..10 {
            // Permite cerrar desde el bucle secuntadario el bucle padre.
            break 'bucle;
        }
    }
}

// Se piden los parametros flow python pero aqui tienes que declararles el tipo si o si
fn pasarParametros(a: i64, b: i64) -> i64 {
    return a + b;
}

fn arraysDesos() {
    // Esto es un array de enteros que contiene maximo 5 valores a la que se le puede poner su mut tambien
    let mut _numeros: [i32; 5] = [1, 2, 3, 4, 5];
    // Si queremos hacer una especie de array con tamaño dinamico tenemos que usar Vec
    let _otro = vec![1, 2, 3];
    // Te detecta automaticamente el tipo del que son los datos de dentro pero solo puede tener 1 tipo a la vez
}
