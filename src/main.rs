mod embeddings;
mod similarity;
mod search;
mod graph;


use embeddings::load_embeddings;
use search::search;
use graph::cooccurrence::CoOccurrenceGraph;

fn main() {

    let embeddings =
        load_embeddings();
    
    let mut graph =
    CoOccurrenceGraph::new();
    
    graph.add_relation(
        "gato",
        "perro"
    );

    graph.add_relation(
        "gato",
        "animal"
    );

    graph.add_relation(
        "gato",
        "mascota"
    );

    graph.add_relation(
        "auto",
        "vehiculo"
    );

    graph.neighbors("gato");

    let degree =
        graph.degree("gato");
    
    let mut hybrid =
        embeddings
            .get("gato")
            .unwrap()
            .clone();

    hybrid.push(
        degree as f32
    );

    println!(
        "{:?}",
        hybrid
    );

    println!(
        "Degree de gato: {}",
        degree
    );

    search(
        "gato",
        &embeddings
    );

}
