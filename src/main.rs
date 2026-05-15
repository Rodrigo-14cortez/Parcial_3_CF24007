/*
================================================================================
FASE 1: ANÁLISIS DE SEGURIDAD Y PROPIEDAD (DOCUMENTACIÓN EN EL CÓDIGO BASE)
================================================================================

1. Documentación de Memoria (Ownership y Option::take):
   - `take()` extrae el valor que hay dentro de un `Option<T>` y deja un `None`
     en su lugar. En el caso de las rotaciones AVL en Rust, nos permite tomar
     propiedad (ownership) temporal del hijo de un nodo de forma segura sin
     dejar la variable original apuntando a datos inválidos, evitando así las
     violaciones del Borrow Checker.

2. Concepto de Box (Box<Nodo>):
   - Rust requiere saber el tamaño exacto de todas las estructuras en tiempo de
     compilación. Un `Nodo` que contiene otro `Nodo` (estructura recursiva) tendría
     un tamaño infinito e incalculable. Usamos `Box<Nodo>` porque guarda el nodo
     dinámicamente en la memoria dinámica (heap) y almacena solamente un puntero
     (de tamaño conocido y fijo) en la memoria estática (stack).

3. Prueba de Escritorio (Inserciones: [5000, 3000, 2000, 4000, 3500, 6000]):
   - Insertar 5000: Raíz.
   - Insertar 3000: Hijo izquierdo de 5000.
   - Insertar 2000: Hijo izquierdo de 3000.
     -> ¡Desbalanceo en 5000! (Caso LL). Rotación simple a la derecha.
     -> La raíz ahora es 3000.
   - Insertar 4000: Hijo derecho de 3000 (izquierdo de 5000).
   - Insertar 3500: Hijo izquierdo de 4000.
     -> ¡Desbalanceo en 5000! (Caso LL). Rotación simple a la derecha en 5000.
   - Insertar 6000: Hijo derecho de 5000.
     -> ¡Desbalanceo en 3000! (Caso RR). Rotación simple a la izquierda en la raíz.
     -> 4000 sube como nueva raíz final.

   Árbol AVL resultante:
            4000
           /    \
        3000    5000
        /   \       \
     2000  3500    6000
================================================================================
*/

// =========================================================
// ESTRUCTURAS DE DATOS
// =========================================================

#[derive(Clone)]
pub struct Vuelo {
    pub id: String,
    pub altitud: i32,
}

pub struct Nodo {
    pub vuelo: Vuelo,
    pub altura: i32,
    pub izquierdo: Option<Box<Nodo>>,
    pub derecho: Option<Box<Nodo>>,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Box<Self> {
        Box::new(Nodo {
            vuelo,
            altura: 1,
            izquierdo: None,
            derecho: None,
        })
    }
}

// =========================================================
// FUNCIONES AUXILIARES DEL AVL
// =========================================================

fn altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(altura(&nodo.izquierdo), altura(&nodo.derecho));
}

fn factor_balance(nodo: &Nodo) -> i32 {
    altura(&nodo.izquierdo) - altura(&nodo.derecho)
}

// =========================================================
// ROTACIONES
// =========================================================

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().unwrap();
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().unwrap();
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// =========================================================
// OPERACIONES DEL ÁRBOL
// =========================================================

fn insertar(nodo: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let mut nodo = match nodo {
        Some(mut n) => {
            if vuelo.altitud < n.vuelo.altitud {
                n.izquierdo = Some(insertar(n.izquierdo.take(), vuelo));
            } else if vuelo.altitud > n.vuelo.altitud {
                n.derecho = Some(insertar(n.derecho.take(), vuelo));
            } else {
                return n; // No se permiten altitudes duplicadas en este diseño
            }
            n
        }
        None => return Nodo::nuevo(vuelo),
    };

    actualizar_altura(&mut nodo);
    let balance = factor_balance(&nodo);

    // Casos de desbalanceo
    if balance > 1 {
        if altura(&nodo.izquierdo.as_ref().unwrap().izquierdo)
            >= altura(&nodo.izquierdo.as_ref().unwrap().derecho)
        {
            return rotar_derecha(nodo); // Caso LL
        } else {
            nodo.izquierdo = Some(rotar_izquierda(nodo.izquierdo.take().unwrap())); // Caso LR
            return rotar_derecha(nodo);
        }
    }
    if balance < -1 {
        if altura(&nodo.derecho.as_ref().unwrap().derecho)
            >= altura(&nodo.derecho.as_ref().unwrap().izquierdo)
        {
            return rotar_izquierda(nodo); // Caso RR
        } else {
            nodo.derecho = Some(rotar_derecha(nodo.derecho.take().unwrap())); // Caso RL
            return rotar_izquierda(nodo);
        }
    }

    nodo
}

fn buscar_vuelo<'a>(nodo: &'a Option<Box<Nodo>>, altitud: i32) -> Option<&'a Vuelo> {
    let mut actual = nodo.as_ref();
    while let Some(n) = actual {
        if altitud < n.vuelo.altitud {
            actual = n.izquierdo.as_ref();
        } else if altitud > n.vuelo.altitud {
            actual = n.derecho.as_ref();
        } else {
            return Some(&n.vuelo);
        }
    }
    None
}

fn eliminar_vuelo(nodo: Option<Box<Nodo>>, altitud: i32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo {
        Some(mut n) => {
            if altitud < n.vuelo.altitud {
                n.izquierdo = eliminar_vuelo(n.izquierdo.take(), altitud);
            } else if altitud > n.vuelo.altitud {
                n.derecho = eliminar_vuelo(n.derecho.take(), altitud);
            } else {
                // Nodo encontrado
                if n.izquierdo.is_none() {
                    return n.derecho.take();
                } else if n.derecho.is_none() {
                    return n.izquierdo.take();
                } else {
                    // Caso con dos hijos: buscar predecesor in-order (máximo del subárbol izquierdo)
                    let temp = n.izquierdo.take().unwrap(); // ¡Se remueve el mut innecesario!
                    let mut max_nodo = &temp;
                    while let Some(ref der) = max_nodo.derecho {
                        max_nodo = der;
                    }
                    n.vuelo = max_nodo.vuelo.clone(); // Reemplazamos datos
                    n.izquierdo = eliminar_vuelo(Some(temp), n.vuelo.altitud);
                }
            }
            n
        }
        None => return None,
    };

    actualizar_altura(&mut nodo);
    let balance = factor_balance(&nodo);

    // Rebalanceo post-eliminación
    if balance > 1 {
        if factor_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
            return Some(rotar_derecha(nodo));
        } else {
            nodo.izquierdo = Some(rotar_izquierda(nodo.izquierdo.take().unwrap()));
            return Some(rotar_derecha(nodo));
        }
    }
    if balance < -1 {
        if factor_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
            return Some(rotar_izquierda(nodo));
        } else {
            nodo.derecho = Some(rotar_derecha(nodo.derecho.take().unwrap()));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

fn imprimir_inorden(nodo: &Option<Box<Nodo>>) {
    if let Some(n) = nodo {
        imprimir_inorden(&n.izquierdo);
        println!(
            "  - Vuelo: {} | Altitud: {} ft",
            n.vuelo.id, n.vuelo.altitud
        );
        imprimir_inorden(&n.derecho);
    }
}

fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: i32, max: i32) -> i32 {
    match nodo {
        Some(n) => {
            let mut count = 0;
            if n.vuelo.altitud >= min && n.vuelo.altitud <= max {
                count += 1;
            }
            if n.vuelo.altitud > min {
                count += vuelos_en_rango(&n.izquierdo, min, max);
            }
            if n.vuelo.altitud < max {
                count += vuelos_en_rango(&n.derecho, min, max);
            }
            count
        }
        None => 0,
    }
}

// =========================================================
// FUNCIÓN PRINCIPAL
// =========================================================

fn main() {
    println!("=================================================");
    println!(" MOTOR DE TRÁFICO AÉREO — ÁRBOL AVL EN RUST ");
    println!("=================================================\n");

    // =========================================================
    // FASE 1 (Muestra en consola)
    // =========================================================

    println!("FASE 1 — ANÁLISIS DE SEGURIDAD Y PROPIEDAD\n");
    println!(
        "-> Las respuestas detalladas de la Fase 1 se encuentran en la documentación al inicio del código base.\n"
    );

    // =========================================================
    // FASE 2
    // =========================================================

    println!("=================================================");
    println!("FASE 2 — LOCALIZACIÓN DE VUELOS");
    println!("=================================================\n");

    let mut radar: Option<Box<Nodo>> = None;

    let datos = vec![
        ("AV123", 5000),
        ("UA456", 3000),
        ("IB101", 2000),
        ("AF999", 4000),
        ("TA222", 3500),
        ("AM777", 6000),
    ];

    println!("Insertando vuelos...\n");

    for (id, alt) in datos {
        println!("Insertando vuelo {} a {} ft", id, alt);

        let vuelo = Vuelo {
            id: id.to_string(),
            altitud: alt,
        };

        radar = Some(insertar(radar.take(), vuelo));
    }

    println!("\nRadar AVL construido correctamente.\n");

    println!("Recorrido IN-ORDER:");
    imprimir_inorden(&radar);

    println!("\nBuscando vuelo a 3500 ft...\n");

    match buscar_vuelo(&radar, 3500) {
        Some(v) => {
            println!("Vuelo encontrado: {} | {} ft", v.id, v.altitud);
        }

        None => {
            println!("No encontrado");
        }
    }

    // =========================================================
    // FASE 3
    // =========================================================

    println!("\n=================================================");
    println!("FASE 3 — DESCENSO Y ATERRIZAJE");
    println!("=================================================\n");

    println!("Eliminando vuelo AM777 (6000 ft)...\n");

    radar = eliminar_vuelo(radar.take(), 6000);

    println!("AVL después de la eliminación:\n");

    imprimir_inorden(&radar);

    // =========================================================
    // FASE 4
    // =========================================================

    println!("\n=================================================");
    println!("FASE 4 — ALERTA DE COLISIÓN");
    println!("=================================================\n");

    let cantidad = vuelos_en_rango(&radar, 2500, 4500);

    println!("Vuelos entre 2500 y 4500 ft: {}", cantidad);

    println!("\nSistema finalizado correctamente.");
}
