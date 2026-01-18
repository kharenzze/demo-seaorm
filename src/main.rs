mod entities;
use crate::entities::simple::Entity as Simple;
use dotenvy;
use sea_orm::{Database, EntityTrait, PaginatorTrait};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let ref db = Database::connect(&database_url).await?;
    db.get_schema_builder().register(Simple).sync(db).await?;

    let command = std::env::args().nth(1);

    if command.is_none() {
        println!("No command provided");
        return Ok(());
    }
    let command = command.unwrap();

    let latest = Simple::find().order_by_id_desc().one(db).await?;

    match command.as_str() {
        "insert" => {
            let id = latest.map(|s| s.id + 1).unwrap_or(1);

            let result = crate::entities::simple::ActiveModel::builder()
                .set_id(id)
                .set_name(format!("my id is {id}"))
                .insert(db)
                .await?;
            println!("Inserted: {result:?}");
        }
        "latest" => {
            println!("Selected: {latest:?}");
        }
        "count" => {
            let count = Simple::find().count(db).await?;
            println!("Count: {count:?}");
        }
        _ => println!("Unknown command: {command}"),
    }
    Ok(())
}
