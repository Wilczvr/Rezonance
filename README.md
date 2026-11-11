# Rezonance

Aplikacja do wyszukiwania filmów, seriali i muzyki według tytułu, nastroju oraz preferencji użytkownika.

# Funkcje

- Rejestracja, logowanie i wylogowanie.
- Profil gustu, kolekcja, oceny i historia wyszukiwania.
- Wyszukiwanie i filtrowanie katalogu.
- Ustawienia interfejsu, w tym rozmiar tekstu 100–200%.

Konta i dane użytkowników są zapisywane w bazie `.data/rezonance.sqlite`, tworzonej przy pierwszym uruchomieniu. Nowa baza nie zawiera użytkowników ani tytułów. Dobór treści opiera się na gatunkach i tagach.

## Pierwsza instalacja

```sh
npm install
npm run tauri:dev
```
