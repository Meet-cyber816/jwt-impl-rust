use std::{collections::HashMap, sync::{Arc, Mutex}};

#[derive(Clone, Debug)]
pub struct AppState {
    pub users: Arc<Mutex<HashMap<String,String>>>,
    pub jwt_secret: String
}
