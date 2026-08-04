mod minimallogger;

use crate::minimallogger::{Logger, MinimalLogger};
use std::{thread, time::Duration};

fn pause(milliseconds: u64) {
    thread::sleep(Duration::from_millis(milliseconds));
}

fn main() -> std::io::Result<()> {
    let mut logger = MinimalLogger::new("log.txt")?;

    logger.trace("Application startup")?;
    pause(150);

    logger
        .sublog("Loading environment configuration")?
        .sublog("Reading application settings")?
        .sublog("Preparing logger output")?
        .lastlog("Configuration loaded successfully")?;

    pause(200);

    logger.debug("Connecting to database")?;
    pause(250);

    logger
        .sublog("Resolving database host")?
        .sublog("Opening connection pool")?
        .sublog("Checking database version")?
        .lastlog("Database connection established")?;

    pause(200);

    logger.warning("Cache directory does not exist")?;
    logger.sublog("Creating cache directory")?;
    logger.lastlog("Cache directory created")?;

    pause(150);

    logger.debug("Loading application modules")?;

    let modules = [
        "authentication",
        "authorization",
        "request router",
        "metrics collector",
        "background worker",
    ];

    for module in modules {
        pause(120);
        logger.sublog(&format!("Loading module: {module}"))?;
    }

    logger.lastlog("All application modules loaded")?;

    pause(200);

    logger.trace("Starting HTTP server")?;
    logger
        .sublog("Binding address 127.0.0.1:8080")?
        .sublog("Registering API routes")?
        .sublog("Installing request middleware")?
        .lastlog("HTTP server is ready")?;

    pause(250);

    logger.debug("Processing incoming requests")?;

    let requests = [
        ("GET", "/api/health", "200 OK"),
        ("GET", "/api/users", "200 OK"),
        ("POST", "/api/login", "201 Created"),
        ("GET", "/api/settings", "200 OK"),
        ("DELETE", "/api/session", "204 No Content"),
    ];

    for (method, path, status) in requests {
        pause(180);
        logger.sublog(&format!("{method} {path} -> {status}"))?;
    }

    logger.lastlog("Request queue processed successfully")?;

    pause(200);

    logger.warning("Response time exceeded 500 ms for /api/users")?;
    logger.sublog("Measured response time: 742 ms")?;
    logger.lastlog("Request completed with warning")?;

    pause(180);

    logger.error("Background worker stopped unexpectedly")?;
    logger
        .sublog("Attempting automatic restart")?
        .sublog("Reinitializing worker state")?
        .lastlog("Background worker restarted")?;

    pause(200);

    logger.debug("Running health checks")?;
    logger
        .sublog("Database: healthy")?
        .sublog("Cache: healthy")?
        .sublog("HTTP server: healthy")?
        .sublog("Background worker: healthy")?
        .lastlog("All health checks passed")?;

    pause(200);

    logger.trace("Generating application summary")?;
    logger
        .sublog("Requests processed: 5")?
        .sublog("Warnings: 2")?
        .sublog("Recoverable errors: 1")?
        .sublog("Uptime: 00:02:41")?
        .lastlog("Summary generated")?;

    pause(150);

    logger.debug("Shutting down application")?;
    logger
        .sublog("Stopping background workers")?
        .sublog("Closing database connections")?
        .sublog("Flushing log file")?
        .lastlog("Application shutdown complete")?;

    Ok(())
}
