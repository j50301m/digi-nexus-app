//! EX12-058 HiAndromon（ハイアンドロモン） — Digimon / Black·Yellow / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Cyborg]/[ME].
//! Digivolve (standard): Black·Yellow Lv.5: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[ME] trait: Cost 3
//!   [DNA Digivolve] Black/purple Lv.5 + red/yellow Lv.5: Cost 0 (2×2 = 4 `DnaReq` lines).
//! [Effect]
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Reveal the top 3 cards of
//!     your deck. You may play 1 play cost 7 or lower [Machine], [Cyborg] or [ME] trait card
//!     among them without paying the cost. Trash the rest.
//!   [All Turns] All of your [ME] trait Digimon gain ＜Alliance＞ and ＜Reboot＞.
//! [Inherited] / [Security] (none)
//! Q&A: none card-specific.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_058::PLAY_FREE_PICK;

/// A play-cost ≤7 [Machine]/[Cyborg]/[ME]-trait PLAYABLE card (Digimon or Tamer).
fn machine_cyborg_me_le7(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card())
        && d.is_play_cost_at_most(7)
        && (crate::card_query::catalog::ex12_058::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_058::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex12_058::TRAIT_EXACT_3.matches(&d))
}

/// The `[All Turns]` aura recipients: the controller's [ME]-trait field Digimon.
fn your_me_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex12_058::TRAIT_EXACT_3.matches(&d)
}

/// box1 (`[On Play][When Digivolving][When Attacking][OPT]`): reveal 3, optionally play 1
/// matching ≤7 free, trash the rest.
fn reveal_play_trash_rest(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let play = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        machine_cyborg_me_le7,
                        0,
                        1,
                        &PLAY_FREE_PICK,
                    ),
                )?
                .first()
                .copied();
            let mut ops = Vec::new();
            if let Some(offset) = play {
                ops.push(Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-058",
    name: "ハイアンドロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::ME],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[ME] trait: Cost 3.
        DigivolveReq {
            traits: &["ME"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(5),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(5),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(5),
            },
            cost: 0,
        },
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
            "【登場時】【進化時】【アタック時】[ターン1回]",
            "【登場時】【進化時】【攻擊時】［每回合1次］",
            "【登场时】【进化时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower [Machine], [Cyborg] or [ME] trait card among them without paying the cost. Trash the rest.",
            "【登場時】【進化時】【アタック時】[ターン1回]自分のデッキの上から3枚オープンする。その中の特徴「マシーン型」/「サイボーグ型」/「ME」を持つ登場コスト7以下のカード1枚をコストを支払わず登場できる。残りは破棄する。",
            "【登場時】【進化時】【攻擊時】［每回合1次］從我方卡組最上面翻開3張卡片。其中1張擁有「機械型」/「生化型」/「ME」特徵登場消耗值7以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
            "【登场时】【进化时】【攻击时】[每回合1次]翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“机械型”/“改造型”/“ME”特征且登场费用不高于7的卡牌。剩余的卡牌丢弃。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| reveal_play_trash_rest(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(your_me_digimon),
        turn: TurnScope::Always,
        // A keyword GRANT reading only static board state — the `DpAndKeyword` contract.
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Reboot),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A cost-7 [Cyborg] Lv.5 — the reveal-play target (≤7 boundary).
    static CY7: CardDef = CardDef {
        number: "T-CY758",
        name: "T-CY758",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A RED Lv.5 [ME] — only the SDC trait line matches (no colour-line ambiguity); also an
    // aura recipient.
    static ME5: CardDef = CardDef {
        number: "T-ME558",
        name: "T-ME558",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL58",
        name: "T-FILL58",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &CY7, &ME5, &FILL])
    }

    #[test]
    fn digivolving_reveals_three_plays_le7_free_and_trashes_rest() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-ME558"]));
        g.players[0].hand = vec!["EX12-058".into()];
        // Deck (front = bottom): after the §8-1-3 draw pops the last card, the top 3 are
        // CY7 (offset 0) then the two non-matching fillers.
        g.players[0].deck = vec![
            "T-FILL58".into(),
            "T-FILL58".into(),
            "T-CY758".into(),
            "T-FILL58".into(), // the digivolve draw
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let d = e.decision().expect("the owned reveal's play choice");
        assert_eq!(
            d.prompt.revealed.len(),
            3,
            "the live reveal batch holds all three cards"
        );
        assert!(
            e.game().players[0].deck.is_empty(),
            "the batch has removed its cards from deck"
        );
        assert!(
            e.game().players[0].trash.is_empty(),
            "no revealed card was trashed before the choice"
        );
        assert_eq!(
            e.game().players[0].hand.len(),
            1,
            "only the normal digivolve draw reached hand"
        );
        r = e.answer_choice(Answer::Indices(vec![0])); // play the sole ≤7 M/C/ME candidate
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 3, "the [ME] SDC line costs 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-CY758")),
            "the revealed cost-7 [Cyborg] was played free"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|t| *t == "T-FILL58")
                .count(),
            2,
            "the rest were TRASHED"
        );
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn aura_grants_alliance_and_reboot_to_me_digimon_only() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-058"]));
        g.players[0].battle.push(inst(2, &["T-ME558"]));
        g.players[0].battle.push(inst(3, &["T-FILL58"]));
        g.players[1].battle.push(inst(10, &["T-ME558"]));
        for iid in [1, 2] {
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Alliance),
                "{iid} ([ME], incl. self) gains ＜Alliance＞"
            );
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Reboot),
                "{iid} ([ME], incl. self) gains ＜Reboot＞"
            );
        }
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Alliance),
            "a non-[ME] Digimon gets nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Reboot),
            "the OPPONENT's [ME] Digimon gets nothing (YourMatching)"
        );
    }
}
