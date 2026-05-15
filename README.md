# Echo Language
Echo is a functional configuration language for defining and managing configuration as code. It is designed to be simple, expressive, and similar to JSON, making it easy to learn and use for developers familiar with JSON.

## Features
- **Functional Programming**: Echo supports functional programming paradigms, allowing you to define functions and use them to create reusable configuration components.
- **JSON-like Syntax**: Echo's syntax is similar to JSON, making it easy for developers to understand and write configurations without needing to learn a completely new syntax.
- **Extensibility**: Echo can be extended with custom functions and libraries, allowing you to tailor it to your specific needs and integrate it with other tools and systems.

## Example Usage
Here is a simple example of an Echo configuration file:
```echo
main = {
    logLevel: "info",
    database: makeDBConfig "localhost" 5432,
    makeDBConfig host port = let username = "admin" in
    {
        host: host,
        port: port,
        username: username,
        password: "password"
    }
}
```

