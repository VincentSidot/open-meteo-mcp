# Open-Meteo MCP Server

A Rust implementation of a Model Context Protocol (MCP) server that provides weather data from the Open-Meteo API.

## Overview

This MCP server exposes weather data tools that can be used by AI assistants like Claude Desktop. It provides access to current weather conditions, hourly forecasts, and geocoding services for any location on Earth.

## Architecture

This project follows a modular Rust architecture:

- `src/main.rs` - Entry point
- `src/server/` - Server implementation
- `src/api/` - API clients (Open-Meteo)
- `src/tools/` - Tool parameter definitions
- `src/models/` - Data models for API responses

## Features

- **Current Weather**: Get current weather conditions for a specific location
- **Hourly Forecast**: Get hourly weather forecasts for up to 168 hours (7 days)
- **Geocoding**: Convert city names to GPS coordinates
- **Current Time**: Get current system time to help understand time references like "tomorrow"
- **STDIO Transport**: Compatible with Claude Desktop and other MCP clients
- **Structured Data**: Returns weather data in both text and structured JSON formats

## Tools

### `get_current_weather`

Get current weather conditions for a specific location.

**Parameters:**
- `latitude` (number, required): Latitude in decimal degrees
- `longitude` (number, required): Longitude in decimal degrees

**Example:**
```json
{
  "latitude": 40.7128,
  "longitude": -74.0060
}
```

### `get_hourly_forecast`

Get hourly weather forecast for a specific location.

**Parameters:**
- `latitude` (number, required): Latitude in decimal degrees
- `longitude` (number, required): Longitude in decimal degrees
- `hours` (integer, optional): Number of hours to forecast (default: 24, min: 1, max: 168)

**Example:**
```json
{
  "latitude": 40.7128,
  "longitude": -74.0060,
  "hours": 48
}
```

### `geocode_city`

Convert a city name to GPS coordinates.

**Parameters:**
- `city` (string, required): Name of the city to geocode
- `count` (integer, optional): Number of results to return (default: 1, min: 1, max: 10)

**Example:**
```json
{
  "city": "New York",
  "count": 3
}
```

### `get_current_time`

Get current system time and date to help understand time references like "tomorrow".

**Parameters:**
- `utc` (boolean, optional): If true, returns time in UTC instead of local time (default: false)

**Example:**
```json
{
  "utc": true
}
```

## Installation

1. Clone this repository:
   ```bash
   git clone https://github.com/your-username/open-meteo-mcp.git
   cd open-meteo-mcp
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run the server:
   ```bash
   cargo run --release
   ```

## Usage

The server communicates over STDIO, making it compatible with Claude Desktop and other MCP clients. When integrated with an MCP-compatible client, you can ask for weather information using natural language.

Example prompts:
- "What's the current weather in New York City?"
- "Give me a 48-hour weather forecast for London."
- "What are the GPS coordinates for Paris?"
- "What time is it? I need to know if it's tomorrow yet."

## API Source

This server uses the [Open-Meteo API](https://open-meteo.com/), which provides free access to weather data and geocoding services without requiring an API key for non-commercial use.

## License

This project is licensed under the MIT License - see the LICENSE file for details.