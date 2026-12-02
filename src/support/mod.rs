use laravel::prelude::*;

pub fn visitor_id(session: &Session) -> String {
    if let Some(id) = session.get::<String>("visitor_id") {
        return id;
    }

    let id = laravel::str::uuid().to_string();

    session.put("visitor_id", &id);

    id
}
