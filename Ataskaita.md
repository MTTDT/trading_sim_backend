# Akcijų prekybos strategijų kūrimo sistema

duombaze ccp


## 1. Sprendžiamo uždavinio aprašymas

### 1.1. Sistemos paskirtis

Projekto tikslas – sukurti akcijų pirkimo ir pardavimo strategijų kūrimo puslapį, kuriame naudotojas gali susikurti arba susirasti strategiją ir patikrinti ją su istoriniais duomenimis prieš taikydamas realiomis sąlygomis.

Platformą sudaro dvi dalys: internetinė aplikacija, kuria naudojasi naudotojai ir administratorius, bei aplikacijų programavimo sąsaja (API).

Prisiregistravęs naudotojas gali sudaryti strategiją, nustatyti indikatorius ir kitus parametrus bei pasidalinti strategija su kitais naudotojais. Administratorius gali panaikinti paslėpti viešas strategijas.

### 1.2. Funkciniai reikalavimai

Neregistruotas naudotojas gali:

- peržiūrėti reprezentacinį puslapį;
- peržiūrėti viešai paskelbtas strategijas;
- užsiregistruoti;
- prisijungti (taip pat ir per GitHub paskyrą).

Registruotas naudotojas gali:

- atsijungti;
- surinkti akcijų kolekciją;
- sukurti strategiją:
  - nustatyti parametrus ir indikatorius,
  - pridėti akcijų kolekciją,
  - patikrinti strategijos veiksmingumą su istoriniais duomenimis;
- paskelbti savo strategiją;
- peržiūrėti viešai paskelbtas strategijas;
- nusikopijuoti viešą strategiją.

Administratorius gali:

- panaikinti viešą strategiją (nutraukti jos skelbimą);
- pašalinti naudotoją.

## 2. Sistemos architektūra

Sistemos sudedamosios dalys:

- **Kliento pusė** – React (su Vite).
- **Serverio pusė** – Rust (su Axum karkasu).
- **Duomenų bazė** – PostgreSQL.

  Visos sistemos dalys įdiegtos viename serveryje – telefone su Termux. Puslapis viešai pasiekiamas per Cloudflare Tunnel, naudotojai jungiasi HTTPS protokolu. Internetinė aplikacija su serveriu bendrauja per API, o su duomenų baze duomenis keičia tik serverio pusė.

<img width="690" height="413" alt="Sistemos diegimo diagrama" src="https://github.com/user-attachments/assets/162eeb30-b83f-4aba-bb6f-01812dff84d9" />

## 3. Naudotojo sąsajos projektas

### 3.1. Strategijų sąrašas

Rodomos naudotojo strategijos. Jas galima ieškoti, atidaryti, ištrinti arba sukurti naują.

**Wireframe**

![1797245533455](image/Ataskaita/1797245533455.png)

**Realizacija**

![Realizacija](image/Ataskaita/1797244348780.png)

### 3.2. Strategijos puslapis

Čia redaguojama strategija, pridedami indikatoriai ir akcijų kolekcijos, paleidžiamas istorinis testavimas, strategija paskelbiama viešai.

**Wireframe**

![]()![1797245582366](image/Ataskaita/1797245582366.png)

**Realizacija**

![Realizacija](image/Ataskaita/1797244411401.png)

### 3.3. Kolekcijos puslapis

Rodomos kolekcijos akcijos. Jas galima pridėti, pakeisti kiekį ir pastabas arba pašalinti.

**Wireframe**

![1797245597480](image/Ataskaita/1797245597480.png)

**Realizacija**

![Realizacija](image/Ataskaita/1797244425800.png)

## 4. API specifikacija

Pilna OpenAPI specifikacija su atsako kodais ir panaudojimo pavyzdžiais pateikta atskirame faile: [api documentation](backend(1).json)


| Metodas          | Kelias                                                | Paskirtis                                                |
| ---------------- | ----------------------------------------------------- | -------------------------------------------------------- |
| GET              | `/health`                                           | Serverio būsenos patikrinimas                           |
| GET              | `/market-data`                                      | Istoriniai akcijų duomenys                              |
| POST             | `/auth/register`                                    | Registracija                                             |
| POST             | `/auth/login`                                       | Prisijungimas                                            |
| POST             | `/auth/refresh`                                     | Prisijungimo pratęsimas                                 |
| POST             | `/auth/logout`                                      | Atsijungimas                                             |
| GET              | `/auth/me`                                          | Prisijungusio naudotojo duomenys                         |
| GET              | `/auth/github`                                      | Prisijungimas per GitHub                                 |
| GET              | `/auth/github/callback`                             | GitHub atsakymo apdorojimas                              |
| GET, POST        | `/users`                                            | Naudotojų sąrašas, sukūrimas                         |
| GET, PUT, DELETE | `/users/{id}`                                       | Naudotojo peržiūra, keitimas, šalinimas               |
| GET              | `/users/{id}/strategies`                            | Naudotojo strategijos                                    |
| GET, POST        | `/strategies`                                       | Strategijų sąrašas, sukūrimas                        |
| GET              | `/strategies/public`                                | Viešos strategijos                                      |
| GET, PUT, DELETE | `/strategies/{id}`                                  | Strategijos peržiūra, keitimas, šalinimas             |
| POST             | `/strategies/{id}/test`                             | Testavimas su istoriniais duomenimis                     |
| POST             | `/strategies/{id}/copy`                             | Strategijos kopijavimas                                  |
| POST             | `/strategies/{id}/unpublish`                        | Viešo skelbimo nutraukimas                              |
| GET, POST        | `/indicators`                                       | Indikatorių sąrašas, sukūrimas                       |
| GET, PUT, DELETE | `/indicators/{id}`                                  | Indikatoriaus peržiūra, keitimas, šalinimas           |
| GET, POST        | `/strategies/{id}/indicators`                       | Strategijos indikatoriai, pridėjimas                    |
| GET, PUT, DELETE | `/strategy-indicators/{id}`                         | Priskirto indikatoriaus peržiūra, keitimas, šalinimas |
| GET, POST        | `/strategies/{sid}/collections`                     | Kolekcijų sąrašas, sukūrimas                         |
| GET, PUT, DELETE | `/strategies/{sid}/collections/{cid}`               | Kolekcijos peržiūra, keitimas, šalinimas              |
| GET, POST        | `/strategies/{sid}/collections/{cid}/holdings`      | Kolekcijos akcijos, pridėjimas                          |
| GET, PUT, DELETE | `/strategies/{sid}/collections/{cid}/holdings/{id}` | Akcijos įrašo peržiūra, keitimas, šalinimas         |
| GET, POST        | `/stocks`                                           | Akcijų sąrašas, sukūrimas                            |
| GET, PUT, DELETE | `/stocks/{id}`                                      | Akcijos peržiūra, keitimas, šalinimas                 |

## 5. Išvados

1. Sukurta internetinė aplikacija ir API, leidžiantys sudaryti strategiją, priskirti jai indikatorius bei akcijų kolekcijas ir patikrinti ją su istoriniais duomenimis. Todėl strategiją galima įvertinti neaukojant tikrų pinigų.
2. Įgyvendintas strategijų skelbimas ir kopijavimas, todėl naudotojas gali pradėti nuo kito sukurtos strategijos, o ne nuo tuščios.
3. Sistema įdiegta telefone su Termux ir pasiekiama per Cloudflare Tunnel. Tai parodo, kad nedidelį projektą galima viešai paskelbti be nuomojamo serverio. Trūkumas – puslapio veikimas priklauso nuo telefono ir jo interneto ryšio, naudojant Claudflare Tunnel yra gaunamas atsitiktinis URL.
