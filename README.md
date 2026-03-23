# BambangShop Publisher App
Tutorial and Example for Advanced Programming 2024 - Faculty of Computer Science, Universitas Indonesia

---

## About this Project
In this repository, we have provided you a REST (REpresentational State Transfer) API project using Rocket web framework.

This project consists of four modules:
1.  `controller`: this module contains handler functions used to receive request and send responses.
    In Model-View-Controller (MVC) pattern, this is the Controller part.
2.  `model`: this module contains structs that serve as data containers.
    In MVC pattern, this is the Model part.
3.  `service`: this module contains structs with business logic methods.
    In MVC pattern, this is also the Model part.
4.  `repository`: this module contains structs that serve as databases and methods to access the databases.
    You can use methods of the struct to get list of objects, or operating an object (create, read, update, delete).

This repository provides a basic functionality that makes BambangShop work: ability to create, read, and delete `Product`s.
This repository already contains a functioning `Product` model, repository, service, and controllers that you can try right away.

As this is an Observer Design Pattern tutorial repository, you need to implement another feature: `Notification`.
This feature will notify creation, promotion, and deletion of a product, to external subscribers that are interested of a certain product type.
The subscribers are another Rocket instances, so the notification will be sent using HTTP POST request to each subscriber's `receive notification` address.

## API Documentations

You can download the Postman Collection JSON here: https://ristek.link/AdvProgWeek7Postman

After you download the Postman Collection, you can try the endpoints inside "BambangShop Publisher" folder.
This Postman collection also contains endpoints that you need to implement later on (the `Notification` feature).

Postman is an installable client that you can use to test web endpoints using HTTP request.
You can also make automated functional testing scripts for REST API projects using this client.
You can install Postman via this website: https://www.postman.com/downloads/

## How to Run in Development Environment
1.  Set up environment variables first by creating `.env` file.
    Here is the example of `.env` file:
    ```bash
    APP_INSTANCE_ROOT_URL="http://localhost:8000"
    ```
    Here are the details of each environment variable:
    | variable              | type   | description                                                |
    |-----------------------|--------|------------------------------------------------------------|
    | APP_INSTANCE_ROOT_URL | string | URL address where this publisher instance can be accessed. |
2.  Use `cargo run` to run this app.
    (You might want to use `cargo check` if you only need to verify your work without running the app.)

## Mandatory Checklists (Publisher)
-   [ ] Clone https://gitlab.com/ichlaffterlalu/bambangshop to a new repository.
-   **STAGE 1: Implement models and repositories**
    -   [ ] Commit: `Create Subscriber model struct.`
    -   [ ] Commit: `Create Notification model struct.`
    -   [ ] Commit: `Create Subscriber database and Subscriber repository struct skeleton.`
    -   [ ] Commit: `Implement add function in Subscriber repository.`
    -   [ ] Commit: `Implement list_all function in Subscriber repository.`
    -   [ ] Commit: `Implement delete function in Subscriber repository.`
    -   [ ] Write answers of your learning module's "Reflection Publisher-1" questions in this README.
-   **STAGE 2: Implement services and controllers**
    -   [ ] Commit: `Create Notification service struct skeleton.`
    -   [ ] Commit: `Implement subscribe function in Notification service.`
    -   [ ] Commit: `Implement subscribe function in Notification controller.`
    -   [ ] Commit: `Implement unsubscribe function in Notification service.`
    -   [ ] Commit: `Implement unsubscribe function in Notification controller.`
    -   [ ] Write answers of your learning module's "Reflection Publisher-2" questions in this README.
-   **STAGE 3: Implement notification mechanism**
    -   [ ] Commit: `Implement update method in Subscriber model to send notification HTTP requests.`
    -   [ ] Commit: `Implement notify function in Notification service to notify each Subscriber.`
    -   [ ] Commit: `Implement publish function in Program service and Program controller.`
    -   [ ] Commit: `Edit Product service methods to call notify after create/delete.`
    -   [ ] Write answers of your learning module's "Reflection Publisher-3" questions in this README.

## Your Reflections
This is the place for you to write reflections:

### Mandatory (Publisher) Reflections

#### Reflection Publisher-1
1. Ya, kita butuh trait, karena untuk aplikasi yang baru berkembang, sangat memungkinkan untuk membutuhkan variasi dari beberapa objek level rendah yang kita buat (+ Mematuhi OCP). Incase di tugas ini, berkemungkinan ada penambahan variasi dari subscribernya sehingga lebih baik jika subscribernya dijadikan trait.
2. Ya, karena untuk kasus ini penggunaan kedua struktur data menurut saya sudah tepat penggunaannya, Vec digunakan pada function list_all agar O(N) (udah paling cepet) dan sisanya ada penggunaan DashMap agar O(1).
3. Ya, kita memerlukan DashMap yang thread safe untuk mengimpelement singleton pattern yang juga sudah digunakan pada program ini sehingga kita memerlukan keduanya.
#### Reflection Publisher-2
1. Pemisahan Service dan Repository dari Model diperlukan untuk menjaga kepatuhan terhadap Single Responsibility Principle (SRP). Jika Model menangani penyimpanan (DB) sekaligus logika bisnis, objek tersebut menjadi terlalu "gemuk" (God Object), sehingga sulit ditest secara terisolasi. Dengan memisahkan keduanya, kita bisa melakukan mocking pada layer Repository saat menguji logika di Service, serta mempermudah transisi teknologi database tanpa merusak alur bisnis inti.
2. Jika hanya menggunakan Model, akan terjadi Tight Coupling yang ekstrem antar entitas. Bayangkan Model Program harus tahu cara memanggil Notification dan mengelola daftar Subscriber secara langsung; setiap perubahan skema pada Notification akan memaksa perubahan kode di dalam Program. Kompleksitas akan meningkat secara eksponensial karena dependensi melingkar (circular dependencies), membuat kode sulit di-maintain dan memperbesar risiko side effects saat ada fitur baru.
3. Postman sangat membantu dalam melakukan Integration Testing secara cepat tanpa harus menunggu UI selesai dibuat. Fitur yang paling krusial adalah Environment Variables untuk berpindah antar base URL (local/staging) secara instan, serta Tests Script (JavaScript) untuk memvalidasi response body dan status code secara otomatis. Selain itu, fitur Collections memungkinkan pendokumentasian API yang rapi sehingga alur request dari Subscriber ke Notification bisa diuji secara sekuensial.
#### Reflection Publisher-3
1. Program secara aktif mengirimkan data Notification langsung ke setiap subscriber melalui fungsi update. Subscriber bersifat pasif dan hanya menerima informasi yang didorong oleh publisher.
2. Kelebihannya adalah subscriber lebih fleksibel karena hanya mengambil data yang dibutuhkan saat diperlukan. Namun, kekurangannya adalah subscriber jadi sangat bergantung pada publisher untuk menarik data, sehingga kode lebih kompleks.
3.Proses pengiriman notifikasi akan bersifat blocking dan sekuensial. Jika satu subscriber lambat merespons, seluruh aplikasi akan tertahan (freeze) sampai semua notifikasi selesai terkirim.