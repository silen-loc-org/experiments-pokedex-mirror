package com.pokedex;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.stream.Collectors;

@RestController
@RequestMapping("/api/pokemon")
public class PokemonController {

    private final PokemonRepository repository;

    public PokemonController(PokemonRepository repository) {
        this.repository = repository;
    }

    @GetMapping
    public List<PokemonDto> list(
            @RequestParam(value = "q", required = false) String q,
            @RequestParam(value = "limit", required = false) Integer limit,
            @RequestParam(value = "offset", required = false, defaultValue = "0") Integer offset) {

        List<Pokemon> all;
        if (q != null && !q.isBlank()) {
            all = repository.findBySearch(q);
        } else {
            all = repository.findAllByOrderByIdAsc();
        }

        int from = Math.max(offset, 0);
        if (from >= all.size()) {
            return List.of();
        }
        int to = (limit == null) ? all.size() : Math.min(from + limit, all.size());
        return all.subList(from, to).stream()
                .map(PokemonDto::fromEntity)
                .collect(Collectors.toList());
    }

    @GetMapping("/{id}")
    public ResponseEntity<?> getOne(@PathVariable Long id) {
        Optional<Pokemon> p = repository.findById(id);
        if (p.isEmpty()) {
            return notFound();
        }
        return ResponseEntity.ok(PokemonDto.fromEntity(p.get()));
    }

    @PostMapping
    public ResponseEntity<PokemonDto> create(@RequestBody PokemonDto dto) {
        Pokemon p = new Pokemon(dto.getName(), dto.getType(), dto.getSpecies(), dto.getDescription());
        Pokemon saved = repository.save(p);
        return ResponseEntity.status(HttpStatus.CREATED).body(PokemonDto.fromEntity(saved));
    }

    @PutMapping("/{id}")
    public ResponseEntity<?> update(@PathVariable Long id, @RequestBody PokemonDto dto) {
        Optional<Pokemon> existing = repository.findById(id);
        if (existing.isEmpty()) {
            return notFound();
        }
        Pokemon p = existing.get();
        p.setName(dto.getName());
        p.setType(dto.getType());
        p.setSpecies(dto.getSpecies());
        p.setDescription(dto.getDescription());
        Pokemon saved = repository.save(p);
        return ResponseEntity.ok(PokemonDto.fromEntity(saved));
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<?> delete(@PathVariable Long id) {
        if (!repository.existsById(id)) {
            return notFound();
        }
        repository.deleteById(id);
        return ResponseEntity.status(HttpStatus.NO_CONTENT).build();
    }

    private ResponseEntity<Map<String, String>> notFound() {
        return ResponseEntity.status(HttpStatus.NOT_FOUND)
                .body(Map.of("error", "Not Found"));
    }
}
