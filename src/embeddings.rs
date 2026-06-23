use std::collections::HashMap;

pub fn load_embeddings() -> HashMap<String, Vec<f32>> {

    let mut embeddings = HashMap::new();

    embeddings.insert(
        "gato".to_string(),
        vec![0.9,0.8,0.1]
    );

    embeddings.insert(
        "perro".to_string(),
        vec![0.8,0.7,0.2]
    );

    embeddings.insert(
        "auto".to_string(),
        vec![0.1,0.2,0.9]
    );

    embeddings.insert(
        "vehiculo".to_string(),
        vec![0.2,0.1,0.8]
    );

    embeddings

}
