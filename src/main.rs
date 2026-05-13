/*
¿Qué hace Box<T>?

Box<T> es un puntero inteligente de Rust que almacena
datos en el heap (memoria dinámica). En árboles AVL se utiliza porque un nodo contiene otros
nodos recursivamente. Sin Box, Rust no podría determinar el tamaño del struct
Nodo en tiempo de compilación.

¿Qué hace Option<T>?

Rust no utiliza null. En su lugar usa: Option<T>
Que puede ser:
- Some(valor)
- None
Esto evita errores de punteros nulos.

¿Qué hace as_ref()?
as_ref() convierte: Option<Box<Nodo>> en: Option<&Box<Nodo>>
Es decir: presta una referencia, no mueve el valor y evita problemas de ownership
Se usa principalmente para consultar información sin consumir el nodo.

¿Qué hace take()?
Usar .take() es como cuando estás moviendo cajas en un estante súper organizado: 
no puedes simplemente desaparecer una caja y dejar el hueco porque el sistema se confunde. 
En Rust, el Borrow Checker necesita saber en todo momento qué hay en cada rama del árbol. 
Si intentamos mover un nodo con una asignación normal, el programa nos da error porque 
estaríamos intentando que dos variables sean dueñas de lo mismo al mismo tiempo.

PRUEBA DE ESCRITORIO

Insertar:
[10, 20, 30, 5, 2, 25]

PASO 1:
10

PASO 2:
10
  \
   20

PASO 3:
10
  \
   20
     \
      30

Desbalance:
Rotación IZQUIERDA en 10

Resultado:

    20
   /  \
 10   30

PASO 4:

      20
     /  \
   10   30
   /
  5

PASO 5:

       20
      /  \
    10   30
    /
   5
  /
 2

Desbalance:
Rotación DERECHA en 10

Resultado:

       20
      /  \
     5   30
    / \
   2 10

PASO 6:

       20
      /  \
     5    30
    / \   /
   2 10 25

Árbol final balanceado.

Análisis de Rust:
El uso de .take() no es opcional ni un capricho sintáctico; es la herramienta que permite "desanclar" 
temporalmente un nodo de la jerarquía sin violar las reglas del Borrow Checker. 
Al extraer el valor y dejar un None en su lugar, el motor garantiza que la memoria nunca quede 
en un estado inconsistente durante el complejo intercambio de punteros de una rotación. 
Esta coreografía técnica asegura que el catálogo de la biblioteca sea tan seguro frente a 
errores de segmentación como eficiente en sus tiempos de búsqueda, demostrando por qué Rust es la 
elección predilecta para sistemas donde el rendimiento y la estabilidad son innegociables.
*/

#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

#[derive(Debug)]
struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// Función auxiliar para obtener la altura de un nodo
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

// Actualiza la altura de un nodo basado en sus hijos
fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// Calcula el factor de balance de un nodo
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// Rotación a la derecha para balancear el árbol
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

// Rotación a la izquierda para balancear el árbol
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// Inserta un libro en el árbol AVL, manteniendo el balance
fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {

    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    if isbn_nuevo < nodo.libro.isbn {

        nodo.izquierdo =
            Some(insertar(nodo.izquierdo.take(), libro));

    } else if isbn_nuevo > nodo.libro.isbn {

        nodo.derecho =
            Some(insertar(nodo.derecho.take(), libro));

    } else {

        return nodo;
    }

    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    // IZQUIERDA - IZQUIERDA
    if balance > 1
        && isbn_nuevo
            < nodo
                .izquierdo
                .as_ref()
                .unwrap()
                .libro
                .isbn
    {
        return rotar_derecha(nodo);
    }

    // DERECHA - DERECHA
    if balance < -1
        && isbn_nuevo
            > nodo
                .derecho
                .as_ref()
                .unwrap()
                .libro
                .isbn
    {
        return rotar_izquierda(nodo);
    }

    // IZQUIERDA - DERECHA
    if balance > 1
        && isbn_nuevo
            > nodo
                .izquierdo
                .as_ref()
                .unwrap()
                .libro
                .isbn
    {

        let hijo_izq =
            nodo.izquierdo.take().unwrap();

        nodo.izquierdo =
            Some(rotar_izquierda(hijo_izq));

        return rotar_derecha(nodo);
    }

    // DERECHA - IZQUIERDA
    if balance < -1
        && isbn_nuevo
            < nodo
                .derecho
                .as_ref()
                .unwrap()
                .libro
                .isbn
    {

        let hijo_der =
            nodo.derecho.take().unwrap();

        nodo.derecho =
            Some(rotar_derecha(hijo_der));

        return rotar_izquierda(nodo);
    }

    nodo
}

// Busca un libro por ISBN en el árbol
fn buscar<'a>(nodo: &'a Option<Box<Nodo>>, isbn: u32) -> Option<&'a Libro> {

    match nodo {

        None => None,

        Some(n) => {

            if isbn == n.libro.isbn {

                Some(&n.libro)

            } else if isbn < n.libro.isbn {

                buscar(&n.izquierdo, isbn)

            } else {

                buscar(&n.derecho, isbn)
            }
        }
    }
}

// Encuentra el libro con el ISBN mínimo en un subárbol
fn encontrar_minimo(nodo: &Box<Nodo>) -> Libro {

    match &nodo.izquierdo {

        Some(izq) => encontrar_minimo(izq),

        None => nodo.libro.clone(),
    }
}

// Elimina un libro del árbol AVL por ISBN, manteniendo el balance
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {

    let mut nodo = match nodo_opt {

        None => return None,

        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {

        nodo.izquierdo =
            eliminar(nodo.izquierdo.take(), isbn);

    } else if isbn > nodo.libro.isbn {

        nodo.derecho =
            eliminar(nodo.derecho.take(), isbn);

    } else {

        // CASO 1: Nodo hoja
        if nodo.izquierdo.is_none()
            && nodo.derecho.is_none()
        {
            return None;
        }

        // CASO 2: Un hijo
        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        }

        if nodo.derecho.is_none() {
            return nodo.izquierdo;
        }

        // CASO 3: Dos hijos
        let sucesor =
            encontrar_minimo(
                nodo.derecho.as_ref().unwrap()
            );

        nodo.libro = sucesor.clone();

        nodo.derecho =
            eliminar(
                nodo.derecho.take(),
                sucesor.isbn,
            );
    }

    actualizar_altura(&mut nodo);

    let balance = obtener_balance(&nodo);

    // IZQUIERDA - IZQUIERDA
    if balance > 1
        && obtener_balance(
            nodo.izquierdo.as_ref().unwrap()
        ) >= 0
    {
        return Some(rotar_derecha(nodo));
    }

    // IZQUIERDA - DERECHA
    if balance > 1
        && obtener_balance(
            nodo.izquierdo.as_ref().unwrap()
        ) < 0
    {

        let hijo_izq =
            nodo.izquierdo.take().unwrap();

        nodo.izquierdo =
            Some(rotar_izquierda(hijo_izq));

        return Some(rotar_derecha(nodo));
    }

    // DERECHA - DERECHA
    if balance < -1
        && obtener_balance(
            nodo.derecho.as_ref().unwrap()
        ) <= 0
    {
        return Some(rotar_izquierda(nodo));
    }

    // DERECHA - IZQUIERDA
    if balance < -1
        && obtener_balance(
            nodo.derecho.as_ref().unwrap()
        ) > 0
    {

        let hijo_der =
            nodo.derecho.take().unwrap();

        nodo.derecho =
            Some(rotar_derecha(hijo_der));

        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

// Cuenta el número total de nodos en el árbol
fn contar_nodos(
    nodo: &Option<Box<Nodo>>,
) -> i32 {

    match nodo {

        None => 0,

        Some(n) => {

            1 + contar_nodos(&n.izquierdo)
                + contar_nodos(&n.derecho)
        }
    }
}

// Encuentra el libro con el ISBN más alto
fn isbn_mayor(
    nodo: &Option<Box<Nodo>>,
) -> Option<&Libro> {

    match nodo {

        None => None,

        Some(n) => {

            if n.derecho.is_none() {

                Some(&n.libro)

            } else {

                isbn_mayor(&n.derecho)
            }
        }
    }
}

// Verifica si el árbol está balanceado (para debugging)
fn esta_balanceado(nodo: &Option<Box<Nodo>>) -> bool {
    match nodo {
        None => true,
        Some(n) => {
            let balance = obtener_balance(n);
            if balance.abs() > 1 {
                return false;
            }
            esta_balanceado(&n.izquierdo) && esta_balanceado(&n.derecho)
        }
    }
}

fn imprimir(
    nodo: &Option<Box<Nodo>>,
    nivel: usize,
) {

    if let Some(n) = nodo {

        imprimir(&n.derecho, nivel + 1);

        println!(
            "{:indent$}[ISBN: {:3}] {}",
            "",
            n.libro.isbn,
            n.libro.titulo,
            indent = nivel * 6
        );

        imprimir(&n.izquierdo, nivel + 1);
    }
}

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;

    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];

    println!("--- SISTEMA AVL DE LIBROS ---\n");

    // Insertar libros
    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }

    println!("--- ÁRBOL INICIAL ---");
    imprimir(&raiz, 0);
    println!("¿Está balanceado? {}\n", esta_balanceado(&raiz));

    // Pruebas de búsqueda
    println!("--- PRUEBAS DE BÚSQUEDA ---");
    let pruebas_busqueda = vec![25, 10, 100, 2];
    for isbn in pruebas_busqueda {
        match buscar(&raiz, isbn) {
            Some(libro) => println!("ISBN {} encontrado: {}", isbn, libro.titulo),
            None => println!("ISBN {} no encontrado", isbn),
        }
    }

    // Prueba de eliminación
    println!("\n--- PRUEBA DE ELIMINACIÓN ---");
    println!("Eliminando ISBN 20...");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);
    println!("¿Está balanceado después de eliminación? {}\n", esta_balanceado(&raiz));

    // Más pruebas de eliminación
    println!("Eliminando ISBN 5 (nodo con dos hijos)...");
    raiz = eliminar(raiz.take(), 5);
    imprimir(&raiz, 0);
    println!("¿Está balanceado? {}\n", esta_balanceado(&raiz));

    // Estadísticas finales
    println!("--- ESTADÍSTICAS FINALES ---");
    println!("Altura total: {}", obtener_altura(&raiz));
    println!("Cantidad de nodos: {}", contar_nodos(&raiz));
    match isbn_mayor(&raiz) {
        Some(libro) => println!("ISBN mayor: {} - {}", libro.isbn, libro.titulo),
        None => println!("Árbol vacío"),
    }
}