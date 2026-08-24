package com.pokedex;

import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

import java.util.List;

public interface PokemonRepository extends JpaRepository<Pokemon, Long> {

    @Query("SELECT p FROM Pokemon p WHERE LOWER(p.name) LIKE LOWER(CONCAT('%', :q, '%')) "
            + "OR LOWER(p.type) LIKE LOWER(CONCAT('%', :q, '%')) ORDER BY p.id ASC")
    List<Pokemon> findBySearch(@Param("q") String q);

    List<Pokemon> findAllByOrderByIdAsc();
}
