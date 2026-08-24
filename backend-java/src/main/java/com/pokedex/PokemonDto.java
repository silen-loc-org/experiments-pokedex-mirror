package com.pokedex;

import com.fasterxml.jackson.annotation.JsonPropertyOrder;

@JsonPropertyOrder({ "id", "name", "type", "species", "description" })
public class PokemonDto {

    private Long id;
    private String name;
    private String type;
    private String species;
    private String description;

    public PokemonDto() {
    }

    public PokemonDto(Long id, String name, String type, String species, String description) {
        this.id = id;
        this.name = name;
        this.type = type;
        this.species = species;
        this.description = description;
    }

    public static PokemonDto fromEntity(Pokemon p) {
        return new PokemonDto(p.getId(), p.getName(), p.getType(), p.getSpecies(), p.getDescription());
    }

    public Long getId() {
        return id;
    }

    public void setId(Long id) {
        this.id = id;
    }

    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public String getType() {
        return type;
    }

    public void setType(String type) {
        this.type = type;
    }

    public String getSpecies() {
        return species;
    }

    public void setSpecies(String species) {
        this.species = species;
    }

    public String getDescription() {
        return description;
    }

    public void setDescription(String description) {
        this.description = description;
    }
}
