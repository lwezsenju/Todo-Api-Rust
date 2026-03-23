# Todo-API

Dieses Projekt ist eine einfache Todo-Web-API, entwickelt mit Rust, Actix-Web und Sea-ORM. Es verwendet SQLite als Datenbank und bietet grundlegende CRUD-Operationen für Todo-Einträge. Das Projekt wurde basierend auf einem Tutorial nachgebaut.

## Voraussetzungen

- Rust (Version 1.70 oder höher)
- SQLite

## Installation

1. Klone das Repository oder lade den Code herunter.
2. Navigiere in das Projektverzeichnis.
3. Installiere die Abhängigkeiten mit Cargo:

   ```
   cargo build
   ```

## Verwendung

Starte den Server mit:

```
cargo run
```

Der Server läuft auf `http://localhost:3000`.

## API-Endpunkte

- `GET /todo_list`: Gibt alle Todos als JSON zurück.
- `GET /todo/{id}`: Gibt ein einzelnes Todo mit der angegebenen ID zurück.
- `POST /add_todo`: Fügt ein neues Todo hinzu. Erwartet JSON mit `content`.
- `PUT /update_todo/{id}`: Aktualisiert ein Todo mit der angegebenen ID. Erwartet JSON mit `content`.
- `DELETE /delete_todo/{id}`: Löscht ein Todo mit der angegebenen ID.

### Beispiel für POST /add_todo

```json
{
  "content": "Neues Todo hinzufügen"
}
```

## Datenbank

Die Anwendung erstellt automatisch eine SQLite-Datenbank-Datei `db.sqlite` beim ersten Start.

