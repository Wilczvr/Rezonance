# Rezonance

Aplikacja do wyszukiwania filmów, seriali i muzyki według tytułu, nastroju oraz preferencji użytkownika.

# Funkcje

- Lokalny profil gustu, kolekcja, oceny i historia wyszukiwania.
- Wyszukiwanie i filtrowanie katalogu.
- Ustawienia interfejsu, w tym rozmiar tekstu 100–200%.

Profil i dane aplikacji są zapisywane lokalnie w bazie `.data/rezonance.sqlite`, tworzonej przy pierwszym uruchomieniu. Nowa baza nie zawiera tytułów. Dobór treści opiera się na gatunkach i tagach.

## Pierwsza instalacja

```sh
npm install
npm run tauri:dev
```
