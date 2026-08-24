package com.pokedex;

import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

import java.util.List;

@Component
public class DataSeeder implements CommandLineRunner {

    private final PokemonRepository repository;

    public DataSeeder(PokemonRepository repository) {
        this.repository = repository;
    }

    @Override
    public void run(String... args) {
        if (repository.count() == 0) {
            List<Pokemon> seed = List.of(
                    new Pokemon("Bulbasaur", "Grass", "Seed",
                            "A strange seed was planted on its back at birth."),
                    new Pokemon("Ivysaur", "Grass", "Seed",
                            "When the bulb on its back grows large, it appears to lose the ability to stand on its hind legs."),
                    new Pokemon("Venusaur", "Grass", "Seed",
                            "The plant blooms when it is absorbing solar energy. It stays on the move to seek sunlight."),
                    new Pokemon("Charmander", "Fire", "Lizard",
                            "Obviously prefers hot places. When it rains, steam is said to spout from the tip of its tail."),
                    new Pokemon("Charmeleon", "Fire", "Flame",
                            "When it swings its burning tail, it elevates the temperature to unbearable levels."),
                    new Pokemon("Charizard", "Fire", "Flame",
                            "Spits fire that is hot enough to melt boulders. Known to cause forest fires unintentionally."),
                    new Pokemon("Squirtle", "Water", "Tiny Turtle",
                            "After birth, its back swells and hardens into a shell. Powerfully sprays foam from its mouth."),
                    new Pokemon("Wartortle", "Water", "Tiny Turtle",
                            "Often hides in water to stalk unwary prey. For swimming fast, it moves its ears to maintain balance."),
                    new Pokemon("Blastoise", "Water", "Shellfish",
                            "A brutal Pokémon with pressurized water jets on its shell. They are used for high-speed tackles."),
                    new Pokemon("Pikachu", "Electric", "Mouse",
                            "When several of these Pokémon gather, their electricity could build and cause lightning storms."));
            repository.saveAll(seed);
        }
    }
}
