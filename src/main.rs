mod embeddings;
mod similarity;
mod search;

use embeddings::load_embeddings;
use search::search;

fn main() {

    let embeddings =
        load_embeddings();

    search(
        "gato",
        &embeddings
    );

}
