# MOI matrix – complex filter

Fixed inputs: `include_cnvs=false`, `stringent=false`, no simple/custom filters.
Variant(s) at chr7, gene `GENE1`. Genotypes: `het`, `hom`, `-` (variant not present = wild type); `*` = parent not selected.
Flags: `dn` = check_for_denovo, `V` = paternal_disease_known (Vater), `M` = maternal_disease_known (Mutter). Same letters as the genotype columns `V` (father) and `M` (mother).

Legend: `✓` kept, `·` rejected, `E` error, `!` = differs from the contract expectation, `(x)` = configuration invalid per contract (no expectation), `[x]` = case left open by the contract.

## DOM – index-only

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · * · * | ✓ | (✓) | (✓) | (✓) | ✓ | (✓) | (✓) | (✓) |
| hom · * · * | · | (·) | (·) | (·) | · | (·) | (·) | (·) |

## DOM – duo-father

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · het · * | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) |
| het · hom · * | ✓ | (✓) | · | (·) | ✓ | (✓) | · | (·) |
| het · - · * | · | (·) | · | (·) | ✓ | (✓) | · | (·) |
| hom · het · * | · | (·) | · | (·) | · | (·) | · | (·) |
| hom · hom · * | · | (·) | · | (·) | · | (·) | · | (·) |
| hom · - · * | · | (·) | · | (·) | · | (·) | · | (·) |
| - · het · * | · | (·) | · | (·) | · | (·) | · | (·) |
| - · hom · * | · | (·) | · | (·) | · | (·) | · | (·) |

## DOM – duo-mother

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · * · het | ✓ | ✓ | (✓) | (✓) | ✓ | ✓ | (✓) | (✓) |
| het · * · hom | ✓ | · | (✓) | (·) | ✓ | · | (✓) | (·) |
| het · * · - | · | · | (·) | (·) | ✓ | · | (✓) | (·) |
| hom · * · het | · | · | (·) | (·) | · | · | (·) | (·) |
| hom · * · hom | · | · | (·) | (·) | · | · | (·) | (·) |
| hom · * · - | · | · | (·) | (·) | · | · | (·) | (·) |
| - · * · het | · | · | (·) | (·) | · | · | (·) | (·) |
| - · * · hom | · | · | (·) | (·) | · | · | (·) | (·) |

## DOM – trio

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · het · het | [✓] | · | · | (·) | [✓] | · | · | (·) |
| het · het · hom | [✓] | · | · | (·) | [✓] | · | · | (·) |
| het · het · - | ✓ | · | ✓ | (·) | ✓ | · | ✓ | (·) |
| het · hom · het | [✓] | · | · | (·) | [✓] | · | · | (·) |
| het · hom · hom | [✓] | · | · | (·) | [✓] | · | · | (·) |
| het · hom · - | ✓ | · | · | (·) | ✓ | · | · | (·) |
| het · - · het | ✓ | ✓ | · | (·) | ✓ | ✓ | · | (·) |
| het · - · hom | ✓ | · | · | (·) | ✓ | · | · | (·) |
| het · - · - | · | · | · | (·) | ✓ | · | · | (·) |
| hom · het · het | · | · | · | (·) | · | · | · | (·) |
| hom · het · hom | · | · | · | (·) | · | · | · | (·) |
| hom · het · - | · | · | · | (·) | · | · | · | (·) |
| hom · hom · het | · | · | · | (·) | · | · | · | (·) |
| hom · hom · hom | · | · | · | (·) | · | · | · | (·) |
| hom · hom · - | · | · | · | (·) | · | · | · | (·) |
| hom · - · het | · | · | · | (·) | · | · | · | (·) |
| hom · - · hom | · | · | · | (·) | · | · | · | (·) |
| hom · - · - | · | · | · | (·) | · | · | · | (·) |
| - · het · het | · | · | · | (·) | · | · | · | (·) |
| - · het · hom | · | · | · | (·) | · | · | · | (·) |
| - · het · - | · | · | · | (·) | · | · | · | (·) |
| - · hom · het | · | · | · | (·) | · | · | · | (·) |
| - · hom · hom | · | · | · | (·) | · | · | · | (·) |
| - · hom · - | · | · | · | (·) | · | · | · | (·) |
| - · - · het | · | · | · | (·) | · | · | · | (·) |
| - · - · hom | · | · | · | (·) | · | · | · | (·) |

## REC – index-only

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · * · * | · | (·) | (·) | (·) | · | (·) | (·) | (·) |
| hom · * · * | ✓ | (✓) | (✓) | (✓) | ✓ | (✓) | (✓) | (✓) |

## REC – duo-father

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · het · * | · | (·) | · | (·) | · | (·) | · | (·) |
| het · hom · * | · | (·) | · | (·) | · | (·) | · | (·) |
| het · - · * | · | (·) | · | (·) | · | (·) | · | (·) |
| hom · het · * | ✓ | (✓) | · | (·) | ✓ | (✓) | · | (·) |
| hom · hom · * | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) |
| hom · - · * | · | (·) | · | (·) | ✓ | (✓) | · | (·) |
| - · het · * | · | (·) | · | (·) | · | (·) | · | (·) |
| - · hom · * | · | (·) | · | (·) | · | (·) | · | (·) |

## REC – duo-mother

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · * · het | · | · | (·) | (·) | · | · | (·) | (·) |
| het · * · hom | · | · | (·) | (·) | · | · | (·) | (·) |
| het · * · - | · | · | (·) | (·) | · | · | (·) | (·) |
| hom · * · het | ✓ | · | (✓) | (·) | ✓ | · | (✓) | (·) |
| hom · * · hom | ✓ | ✓ | (✓) | (✓) | ✓ | ✓ | (✓) | (✓) |
| hom · * · - | · | · | (·) | (·) | ✓ | · | (✓) | (·) |
| - · * · het | · | · | (·) | (·) | · | · | (·) | (·) |
| - · * · hom | · | · | (·) | (·) | · | · | (·) | (·) |

## REC – trio

| Idx · V · M | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| het · het · het | · | · | · | (·) | · | · | · | (·) |
| het · het · hom | · | · | · | (·) | · | · | · | (·) |
| het · het · - | · | · | · | (·) | · | · | · | (·) |
| het · hom · het | · | · | · | (·) | · | · | · | (·) |
| het · hom · hom | · | · | · | (·) | · | · | · | (·) |
| het · hom · - | · | · | · | (·) | · | · | · | (·) |
| het · - · het | · | · | · | (·) | · | · | · | (·) |
| het · - · hom | · | · | · | (·) | · | · | · | (·) |
| het · - · - | · | · | · | (·) | · | · | · | (·) |
| hom · het · het | ✓ | · | · | (·) | ✓ | · | · | (·) |
| hom · het · hom | ✓ | ✓ | · | (·) | ✓ | ✓ | · | (·) |
| hom · het · - | · | · | · | (·) | ✓ | · | · | (·) |
| hom · hom · het | ✓ | · | ✓ | (·) | ✓ | · | ✓ | (·) |
| hom · hom · hom | ✓ | · | · | (·) | ✓ | · | · | (·) |
| hom · hom · - | · | · | ✓ | (·) | ✓ | · | ✓ | (·) |
| hom · - · het | · | · | · | (·) | ✓ | · | · | (·) |
| hom · - · hom | · | ✓ | · | (·) | ✓ | ✓ | · | (·) |
| hom · - · - | · | · | · | (·) | ✓ | · | · | (·) |
| - · het · het | · | · | · | (·) | · | · | · | (·) |
| - · het · hom | · | · | · | (·) | · | · | · | (·) |
| - · het · - | · | · | · | (·) | · | · | · | (·) |
| - · hom · het | · | · | · | (·) | · | · | · | (·) |
| - · hom · hom | · | · | · | (·) | · | · | · | (·) |
| - · hom · - | · | · | · | (·) | · | · | · | (·) |
| - · - · het | · | · | · | (·) | · | · | · | (·) |
| - · - · hom | · | · | · | (·) | · | · | · | (·) |

## COMP_HET – index-only

| Components (father,mother) | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| A(*,*) + B(*,*) | ✓ | (✓) | (✓) | (✓) | ✓ | (✓) | (✓) | (✓) |

## COMP_HET – duo-father

| Components (father,mother) | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| A(het,*) + B(het,*) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) |
| A(het,*) + B(hom,*) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) |
| A(-,*) + B(het,*) | · | (·) | · | (·) | ✓ | (✓) | ✓ | (✓) |
| A(hom,*) + B(hom,*) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) | ✓ | (✓) |
| A(-,*) + B(hom,*) | · | (·) | · | (·) | ✓ | (✓) | ✓ | (✓) |
| A(-,*) + B(-,*) | · | (·) | · | (·) | ✓ | (✓) | ✓! | (✓) |

## COMP_HET – duo-mother

| Components (father,mother) | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| A(*,het) + B(*,het) | ✓ | ✓ | (✓) | (✓) | ✓ | ✓ | (✓) | (✓) |
| A(*,het) + B(*,hom) | ✓ | ✓ | (✓) | (✓) | ✓ | ✓ | (✓) | (✓) |
| A(*,-) + B(*,het) | · | · | (·) | (·) | ✓ | ✓ | (✓) | (✓) |
| A(*,hom) + B(*,hom) | ✓ | ✓ | (✓) | (✓) | ✓ | ✓ | (✓) | (✓) |
| A(*,-) + B(*,hom) | · | · | (·) | (·) | ✓ | ✓ | (✓) | (✓) |
| A(*,-) + B(*,-) | · | · | (·) | (·) | ✓ | ✓! | (✓) | (✓) |

## COMP_HET – trio

| Components (father,mother) | none | M | V | V+M | dn | dn+M | dn+V | dn+V+M |
|---|---|---|---|---|---|---|---|---|
| A(het,het) + B(het,het) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,het) + B(het,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,-) + B(het,het) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(het,het) + B(hom,het) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,het) + B(hom,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,het) + B(hom,-) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(het,het) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,hom) + B(het,het) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(het,het) | · | · | · | · | ✓ | · | · | · |
| A(het,hom) + B(het,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,-) + B(het,hom) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(het,hom) + B(hom,het) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,hom) + B(hom,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(het,hom) + B(hom,-) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(het,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,hom) + B(het,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(het,hom) | · | · | · | · | ✓ | · | · | · |
| A(het,-) + B(het,-) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(het,-) + B(hom,het) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(het,-) + B(hom,hom) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(het,-) + B(hom,-) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(het,-) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| A(-,hom) + B(het,-) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| A(-,-) + B(het,-) | · | · | · | · | ✓ | · | ✓ | · |
| A(hom,het) + B(hom,het) | ✓ | · | · | · | ✓ | · | · | · |
| A(hom,het) + B(hom,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(hom,-) + B(hom,het) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(hom,het) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,hom) + B(hom,het) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(hom,het) | · | · | · | · | ✓ | · | · | · |
| A(hom,hom) + B(hom,hom) | ✓ | · | · | · | ✓ | · | · | · |
| A(hom,-) + B(hom,hom) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(hom,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,hom) + B(hom,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(hom,hom) | · | · | · | · | ✓ | · | · | · |
| A(hom,-) + B(hom,-) | ✓ | · | ✓ | · | ✓ | · | ✓ | · |
| A(-,het) + B(hom,-) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| A(-,hom) + B(hom,-) | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| A(-,-) + B(hom,-) | · | · | · | · | ✓ | · | ✓ | · |
| A(-,het) + B(-,het) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,het) + B(-,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(-,het) | · | · | · | · | ✓ | ✓ | · | · |
| A(-,hom) + B(-,hom) | ✓ | ✓ | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(-,hom) | · | · | · | · | ✓ | ✓ | · | · |
| A(-,-) + B(-,-) | · | · | · | · | ✓ | · | · | · |

## Summary

| Mode | Topology | matches contract | deviations | invalid config | open |
|---|---|---|---|---|---|
| DOM | index-only | 4 | 0 | 12 | 0 |
| DOM | duo-father | 32 | 0 | 32 | 0 |
| DOM | duo-mother | 32 | 0 | 32 | 0 |
| DOM | trio | 148 | 0 | 52 | 8 |
| REC | index-only | 4 | 0 | 12 | 0 |
| REC | duo-father | 32 | 0 | 32 | 0 |
| REC | duo-mother | 32 | 0 | 32 | 0 |
| REC | trio | 156 | 0 | 52 | 0 |
| COMP_HET | index-only | 2 | 0 | 6 | 0 |
| COMP_HET | duo-father | 23 | 1 | 24 | 0 |
| COMP_HET | duo-mother | 23 | 1 | 24 | 0 |
| COMP_HET | trio | 360 | 0 | 0 | 0 |

## Deviations from the contract (2)

- COMP_HET / duo-father / flags `dn+V` / `A(-,*) + B(-,*)`: engine Kept, contract expects Reject
- COMP_HET / duo-mother / flags `dn+M` / `A(*,-) + B(*,-)`: engine Kept, contract expects Reject
