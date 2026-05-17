# Online Shop Inventory Management System

This project is a basic inventory management system developed using core Object-Oriented Programming (OOP) principles. It tracks physical and digital items, food deliveries, and streaming services, utilizing a simple Graphical User Interface (GUI) built with Java Swing.

## Project Structure & OOP Principles

This assignment applies fundamental software design concepts:

* **Interfaces**: The `Service` interface defines the standard behaviors required by all service types across the system.
* **Abstract Classes**: The `Item` abstract class encapsulates shared properties and methods for all product variants.
* **Inheritance**: `PhysicalItem` and `DigitalItem` extend the `Item` base class to implement specific logic.
* **Polymorphism**: Various service types are managed uniformly through generic `Service` references.
* **Encapsulation**: State variables are restricted using `private` and `protected` modifiers, exposing data safely via getters and setters.

## Notes

This assignment **strictly** follows lecturer's docs. Some parts may not be exactly as expected, but everything aligns with the guidelines provided.