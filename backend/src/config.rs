use anyhow::Context;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url:       String,
    pub jwt_secret:         String,
    pub jwt_expires_hours:  i64,
    pub jwt_refresh_days:   i64,
    pub host:               String,
    pub port:               u16,
    pub smtp_host:          String,
    pub smtp_port:          u16,
    pub smtp_user:          String,
    pub smtp_password:      String,
    pub smtp_from:          String,
    pub google_tercero_id:   Option<String>,
    pub google_client_secret: Option<String>,
    pub frontend_url:       String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url:         std::env::var("DATABASE_URL")
                                    .context("DATABASE_URL requerida")?,
            jwt_secret:           std::env::var("JWT_SECRET")
                                    .context("JWT_SECRET requerida")?,
            jwt_expires_hours:    std::env::var("JWT_EXPIRES_HOURS")
                                    .unwrap_or("8".into()).parse()?,
            jwt_refresh_days:     std::env::var("JWT_REFRESH_DAYS")
                                    .unwrap_or("7".into()).parse()?,
            host:                 std::env::var("HOST").unwrap_or("127.0.0.1".into()),
            port:                 std::env::var("PORT").unwrap_or("8080".into()).parse()?,
            smtp_host:            std::env::var("SMTP_HOST").unwrap_or_default(),
            smtp_port:            std::env::var("SMTP_PORT").unwrap_or("587".into()).parse()?,
            smtp_user:            std::env::var("SMTP_USER").unwrap_or_default(),
            smtp_password:        std::env::var("SMTP_PASSWORD").unwrap_or_default(),
            smtp_from:            std::env::var("SMTP_FROM").unwrap_or_default(),
            google_tercero_id:     std::env::var("GOOGLE_CLIENT_ID").ok()
                                    .filter(|s| !s.is_empty()),
            google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET").ok()
                                    .filter(|s| !s.is_empty()),
            frontend_url:         std::env::var("FRONTEND_URL")
                                    .unwrap_or("http://localhost:5173".into()),
        })
    }

    pub fn google_oauth_enabled(&self) -> bool {
        self.google_tercero_id.is_some() && self.google_client_secret.is_some()
    }

    pub fn smtp_enabled(&self) -> bool {
        !self.smtp_host.is_empty() && !self.smtp_user.is_empty()
    }
}
