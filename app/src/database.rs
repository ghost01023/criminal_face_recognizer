use crate::entities::{criminal, criminal_photo, detective};
use chrono::Utc;
use sea_orm::*;
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct NewCriminalData {
    pub name: String,
    pub fathers_name: Option<String>,
    pub arrested_location: Option<String>,
    pub no_of_crimes: u32,
    pub charge: Option<String>,
    pub sex: Option<String>,
    pub age: Option<u8>,
    pub race: Option<String>,
    pub height_cm: Option<u16>,
    pub weight_kg: Option<u16>,
    pub eyes: Option<String>,
    pub hair: Option<String>,
    pub complexion: Option<String>,
    pub description: Option<String>,
    pub case_number: Option<String>,
    pub officer_assigned: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CriminalDB {
    pub connection: Arc<DatabaseConnection>,
}

impl CriminalDB {
    pub async fn new(db_url: &str) -> Result<Self, DbErr> {
        println!("Attempting to connect to DB");

        let mut opt = ConnectOptions::new(db_url.to_owned());
        opt.max_connections(10)
            .min_connections(2)
            .connect_timeout(Duration::from_secs(10))
            .idle_timeout(Duration::from_secs(300))
            .sqlx_logging(true);

        let connection = Database::connect(opt).await.map_err(|err| {
            eprintln!("Database connection failed: {err}");
            err
        })?;

        println!("Database connection established");

        Ok(Self {
            connection: Arc::new(connection),
        })
    }

    pub async fn add_criminal(&self, data: NewCriminalData) -> Result<u32, DbErr> {
        let new_criminal = criminal::ActiveModel {
            name: Set(data.name),
            fathers_name: Set(data.fathers_name),
            arrested_location: Set(data.arrested_location),
            no_of_crimes: Set(data.no_of_crimes),
            date_of_arrest: Set(Utc::now()),
            charge: Set(data.charge),
            sex: Set(data.sex),
            age: Set(data.age),
            race: Set(data.race),
            height_cm: Set(data.height_cm),
            weight_kg: Set(data.weight_kg),
            eyes: Set(data.eyes),
            hair: Set(data.hair),
            complexion: Set(data.complexion),
            description: Set(data.description),
            case_number: Set(data.case_number),
            officer_assigned: Set(data.officer_assigned),
            ..Default::default()
        };

        let result = criminal::Entity::insert(new_criminal)
            .exec(self.connection.as_ref())
            .await?;

        Ok(result.last_insert_id)
    }

    pub async fn get_criminal(&self, id: u32) -> Result<Option<criminal::Model>, DbErr> {
        criminal::Entity::find()
            .filter(criminal::Column::CriminalId.eq(id))
            .one(self.connection.as_ref())
            .await
    }

    pub async fn list_criminals(&self) -> Result<Vec<criminal::Model>, DbErr> {
        criminal::Entity::find()
            .order_by_desc(criminal::Column::CriminalId)
            .all(self.connection.as_ref())
            .await
    }

    pub async fn list_detectives(&self) -> Result<Vec<detective::Model>, DbErr> {
        detective::Entity::find()
            .order_by_asc(detective::Column::Name)
            .all(self.connection.as_ref())
            .await
    }

    pub async fn get_criminal_photos(
        &self,
        criminal_id: u32,
    ) -> Result<Vec<criminal_photo::Model>, DbErr> {
        criminal_photo::Entity::find()
            .filter(criminal_photo::Column::CriminalId.eq(criminal_id))
            .all(self.connection.as_ref())
            .await
    }

    pub async fn get_criminal_with_photos(
        &self,
        id: u32,
    ) -> Result<Option<(criminal::Model, Vec<criminal_photo::Model>)>, DbErr> {
        let criminal = match self.get_criminal(id).await? {
            Some(c) => c,
            None => return Ok(None),
        };

        let photos = self.get_criminal_photos(id).await?;
        Ok(Some((criminal, photos)))
    }

    pub async fn add_criminal_photo(
        &self,
        criminal_id: u32,
        photo_bytes: Vec<u8>,
    ) -> Result<u32, DbErr> {
        let new_photo = criminal_photo::ActiveModel {
            criminal_id: Set(criminal_id),
            photo: Set(photo_bytes),
            ..Default::default()
        };

        let result = criminal_photo::Entity::insert(new_photo)
            .exec(self.connection.as_ref())
            .await?;

        Ok(result.last_insert_id)
    }
}
