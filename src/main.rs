/*
    basic usage of axum to make an API call, deserialize the response
    and reserialize to provide a string response

    the example api call gets info about books using ISBN and the
    openlibrary.org api
*/

use axum::{
    extract::Query,
    routing::get,
    Router,
};
use serde::{Serialize, Deserialize};
use serde_json;
use reqwest;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/get-book", get(openlib_get_book));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct Params {
    isbn: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_snake_case)]
struct OpenLibResponse {
    numFound: i32,
    start: i32,
    numFoundExact: bool,
    num_found: i32,
    q: String,
    documentation_url: String,
    offset: Option<i32>,
    docs: Vec<Doc>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Doc {
    author_name: Option<Vec<String>>,
    title: Option<String>,
    subtitle: Option<String>,
    first_publish_year: Option<i32>,
    language: Option<Vec<String>>,
    number_of_pages_median: Option<i32>,
}

async fn root() -> String {
    "Welcome!".to_string()
}

async fn openlib_get_book(Query(params): Query<Params>) -> String {
    let isbn_base_url = "https://openlibrary.org/search.json?isbn=";
    let return_fields = "author_name,title,subtitle,first_publish_year,language,number_of_pages_median";
    
    // deserialize to a struct
    let response = reqwest::get(format!("{}{}&fields={}", isbn_base_url, params.isbn, return_fields))
        .await.unwrap()
        .json::<OpenLibResponse>()
        .await.unwrap();
    
    // serialize back to a string
    let json_string = serde_json::to_string(&response).unwrap();

    json_string
}