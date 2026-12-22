use serde::Deserialize;
use crate::models::FinsSetup;

#[derive(Debug, Clone, Deserialize)]
pub struct CreateBoardDto {
    pub brand: String,
    pub model: String,
    pub length_inches: f32,
    pub liters: f32,
    pub fins_setup: FinsSetup,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateBoardDto {
    pub brand: Option<String>,
    pub model: Option<String>,
    pub length_inches: Option<f32>,
    pub liters: Option<f32>,
    pub fins_setup: Option<FinsSetup>,
    pub description: Option<Option<String>>,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_ausente_nao_mexe() {
        let dto: UpdateBoardDto = serde_json::from_str(r#"{}"#).unwrap();
        assert_eq!(dto.description, None);
    }

    #[test]
    fn description_null_apaga() {
        let dto: UpdateBoardDto = serde_json::from_str(r#"{"description": null}"#).unwrap();
        assert_eq!(dto.description, Some(None));
    }

    #[test]
    fn description_texto_troca() {
        let dto: UpdateBoardDto = serde_json::from_str(r#"{"description": "nova"}"#).unwrap();
        assert_eq!(dto.description, Some(Some("nova".to_string())));
    }
}