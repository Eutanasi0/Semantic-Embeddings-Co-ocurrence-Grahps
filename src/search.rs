use std::collections::HashMap;

use crate::similarity::cosine_similarity;

pub fn search(
    word: &str,
    embeddings: &HashMap<String,Vec<f32>>
) {

    let query =
        embeddings.get(word)
        .unwrap();

    println!("Consulta: {}\n", word);

    for (term, vector) in embeddings {

        let score =
            cosine_similarity(
                query,
                vector
            );

        println!(
            "{} => {:.4}",
            term,
            score
        );
    }
}
