# Akcijų prekybos strategijų kūrimo sistema


## 1. Sprendžiamo uždavinio aprašymas

### 1.1. Sistemos paskirtis

Projekto tikslas – sukurti akcijų pirkimo ir pardavimo strategijų kūrimo puslapį, kuriame naudotojas gali susikurti arba susirasti strategiją ir patikrinti ją su istoriniais duomenimis prieš taikydamas realiomis sąlygomis.

Platformą sudaro dvi dalys: internetinė aplikacija, kuria naudojasi naudotojai ir administratorius, bei aplikacijų programavimo sąsaja (API).

Prisiregistravęs naudotojas gali sudaryti strategiją, nustatyti indikatorius ir kitus parametrus bei pasidalinti strategija su kitais naudotojais. Administratorius gali panaikinti arba paslėpti viešas strategijas.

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

  Visos sistemos dalys įdiegtos viename serveryje – telefone su Termux. Puslapis (frontend ir backend atskirai) viešai pasiekiamas per Cloudflare Tunnel, naudotojai jungiasi HTTPS protokolu.  Internetinė aplikacija su serveriu bendrauja API užklausomis per HTTPS, nors ir abi aplikacijos yra tame pačiame serveryje, jos komunikuoja netiesiogiai. Su duomenų baze bendraujama tik iš serverio pusės, lokaliai. Taip pat buvo naudojami ir Yahoo akcijų API, kad būtų galima gauti istorinius duomenis ir GitHub OAuth autentifikacijos API, kad būtų galima prisijungti su Github paskyra.

![1797603955657](image/Ataskaita/1797603955657.png)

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

1. Vite karkaso naudojimas palengvino web aplikacijos kūrimą ir paleidimą, nes jis iš karto suteikia paruoštą dev serverį ir paprastą build procesą.
2. Rust kalba sukompiliuotas serveris yra vienas vykdomasis failas, kuriam reikia mažai atminties ir procesoriaus resursų, todėl jis tinka veikti Termux (Telefono) aplinkoje.
3. Sistema įdiegta telefone su Termux ir pasiekiama per Cloudflare Tunnel. Tai parodo, kad nedidelį projektą galima viešai paskelbti be nuomojamo serverio. Trūkumas – puslapio veikimas priklauso nuo telefono ir jo interneto ryšio, naudojant Cloudflare Tunnel yra gaunamas atsitiktinis URL.
4. Web aplikacijos ir Axum aplikacijos komunikacija yra netiesioginė, todėl atsiranda papildomas maršrutas (aplinkkelis), tačiau tai suteikia patogumą, nes naudotojas gali pasiekti Axum aplikaciją. Žvelgiant atgal, galima buvo padaryti tiesioginę komunikaciją tarp Web ir Axum aplikacijų, o tarpinį serverį (proxy) palikti tik tam, kad naudotojas galėtų pasiekti Axum aplikaciją.
