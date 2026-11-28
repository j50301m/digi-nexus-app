//! BT25-038 Shakkoumon（シャッコウモン） — Digimon / Yellow·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Free /
//!   [Mutant]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.4: Cost 4 | Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3 ·
//!   [DNA Digivolve] Yellow Lv.4 + blue/black Lv.4: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] You may place 1 [Angel], [Archangel], [Three Great Angels] or
//!     [Iliad] trait Digimon card from your hand or your Digimon's digivolution cards as the top
//!     or bottom security card. Then, if DNA digivolving, trash both players' top security cards.
//!   [All Turns] [Once Per Turn] When your security stack is added to, ＜De-Digivolve 1＞ 1 of
//!     your opponent's Digimon.
//!   (Rule) Trait: Has [Angel] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's
//!     Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q&A: Q6305 — simultaneous security-check triggers: [Security] effects first, then turn-player-first pending resolution (§15-4; no card action needed).
//!
//! - `[DNA Digivolve] Yellow Lv.4 + blue/black Lv.4` = TWO `DnaReq` lines (`DnaSourceSpec` is
//!   single-colour): yellow+blue and yellow+black, both cost 0.
//!
//! References: §15-8-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_038::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt25_038::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_038::MODE_BOTTOM_SECURITY;
use crate::decision::prompt::catalog::bt25_038::MODE_TOP_SECURITY;
use crate::decision::prompt::catalog::bt25_038::PLACE_PICK;
use crate::decision::prompt::catalog::bt25_038::PLACE_WHERE;

/// "1 [Angel], [Archangel], [Three Great Angels] or [Iliad] trait Digimon card".
fn angel_family_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (crate::card_query::catalog::bt25_038::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_038::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_038::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt25_038::TRAIT_EXACT_4.matches(&d))
}

/// `[On Play]/[When Digivolving]`: optional place (hand OR any of your Digimon's digivolution
/// cards → top/bottom security), then — if this was a DNA digivolution — trash both players' top
/// security cards.
fn place_then_dna_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(SelectionSource, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| angel_family_digimon(&d))
        })
        .map(|(i, c)| (SelectionSource::Hand(i), c.clone()))
        .collect();
    // "your Digimon's digivolution cards" — every card strictly below the top of any of the
    // controller's battle-area Digimon (Shakkoumon's own stack included).
    for inst in ctx.game.battle(p) {
        let is_digimon_host =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !is_digimon_host {
            continue;
        }
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if angel_family_digimon(&d) {
                cands.push((
                    SelectionSource::Under {
                        host: inst.iid(),
                        position: si,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    let mut ops = Vec::new();
    if !cands.is_empty() {
        let sources: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        if let Some(src) = ctx
            .choose_card_sources_prompt(&sources, (0, 1), &PLACE_PICK)?
            .first()
            .cloned()
        {
            let bottom = ctx
                .pick_mode_prompt(&[&MODE_TOP_SECURITY, &MODE_BOTTOM_SECURITY], &PLACE_WHERE)?
                == 1;
            ops.push(match src {
                SelectedSource::Hand(index) => Op::PlaceHandCardOnSecurityTopFacedown {
                    player: p,
                    index,
                    bottom,
                    face_up: false,
                },
                SelectedSource::Under(selected) => {
                    let card = selected;
                    Op::Simultaneous(Simultaneous::PlaceDigivolutionCardsOnSecurity {
                        order: PlacementOrder::Choose,
                        host: card.host(),
                        cards: vec![card],
                        bottom,
                    })
                }
                SelectedSource::Trash(_) | SelectedSource::Link { .. } => {
                    return Ok(Outcome::Nothing);
                }
            });
        }
    }
    // "Then, if DNA digivolving, trash both players' top security cards." — mandatory, gated on
    // the carried event (a plain play/digivolve never satisfies it). Own side first.
    if let Event::Digivolved { dna: true, .. } = ctx.event.clone() {
        ops.extend(
            Simultaneous::TrashSecurity {
                targets: vec![(p, 1), (1 - p, 1)],
            }
            .into_ops(),
        );
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[All Turns][OPT]`: when YOUR security stack is added to → ＜De-Digivolve 1＞ 1 opponent Digimon.
fn dedigivolve_on_security_add(ctx: &Ctx) -> RunResult {
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[All Turns][OPT]`: when YOUR security stack is removed from → 1 opponent Digimon
/// gets -4000 DP for the turn.
fn debuff_on_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-038",
    name: "シャッコウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    // "Yellow Lv.4 + blue/black Lv.4: Cost 0" — the colour alternative = two DnaReq lines.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    traits: &[
        crate::TypeTrait::MUTANT,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["天使型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-4000。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place 1 [Angel], [Archangel], [Three Great Angels] or [Iliad] trait Digimon card from your hand or your Digimon's digivolution cards as the top or bottom security card. Then, if DNA digivolving, trash both players' top security cards.",
                "【登場時】【進化時】自分の手札かデジモンの進化元から、特徴「天使型」/「大天使型」/「三大天使」/「イリアス」を持つデジモンカード1枚をセキュリティの上か下に置ける。その後、ジョグレス進化していたなら、お互いのセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】從我方手牌中或從數碼寶貝的進化元中，可將1張擁有「天使型」/「大天使型」/「三大天使」/「伊利亞斯」特徵的數碼寶貝卡放置在安全區的上面或下面。之後，若進行合體進化，雙方從安全區最上面廢除1張卡片。",
                "【登场时】【进化时】可以从我方手牌中或我方数码宝贝的进化源中，将1张拥有“天使型”/“大天使型”/“三大天使”/“伊利亚斯”特征的数码宝贝卡牌置于安防区最上方或最下方。此后，若进行了合步进化，则丢弃双方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is added to, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]自分のセキュリティが増えたとき、相手のデジモン1体を≪退化1≫。",
                "【雙方回合】［每回合1次］我方安全區卡片增加時，將對方1隻數碼寶貝《退化1》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌增加时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_dna_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_then_dna_trash(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| dedigivolve_on_security_add(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| debuff_on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL4: CardDef = CardDef {
        number: "T-ANGEL4",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // DNA sources: yellow Lv.4 / black Lv.4 (no Angel-family traits — no place candidates).
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Main]: an EFFECT trashes the controller's own top security card (the removed-box probe).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTRASH",
        name: "Sectrashtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.dna.len(), 2, "yellow+blue and yellow+black DNA lines");
        assert!(CARD.dna.iter().all(|r| r.cost == 0));
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            test_base_traits(&CARD).any(|t| t == "天使型"),
            "(Rule) trait folds into base_traits"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "突然変異型"));
    }

    // [On Play]: place the hand [Angel] to the OWN security TOP → the add then fires this card's
    // own [All Turns] add-box (chain) → ＜De-Digivolve 1＞ the opponent's stack.
    #[test]
    fn on_play_place_triggers_own_add_box_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &OPP, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-038".into(), "T-ANGEL4".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-FILL", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // place gate
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // T-ANGEL4
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        ); // top
        // The pending CardAddedToSecurity box: mandatory De-Digivolve pick.
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 9 - 8, "play cost 8 paid");
        assert_eq!(c.players[0].security.len(), 2);
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-ANGEL4"),
            "placed on TOP of the own security stack"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-FILL".to_string()],
            "＜De-Digivolve 1＞ trashed the opponent's top stacked card"
        );
    }

    // DNA digivolve: the "if DNA digivolving" arm trashes BOTH players' top security cards even
    // when the optional place has no candidates.
    #[test]
    fn dna_digivolving_trashes_both_top_security_cards() {
        let reg = Registry::new(vec![&CARD, &Y4, &B4, &FILL, &OPP]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(3, &["T-Y4"]));
        g.players[0].battle.push(inst(4, &["T-B4"]));
        g.players[0].hand = vec!["BT25-038".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-2 DNA draw 1
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [3, 4],
        });
        // The DNA trash of the OWN security fires no live box here (the inherited copy is the
        // active top, not a digivolution card) — but drain defensively.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "DNA cost 0");
        assert_eq!(c.players[0].security.len(), 1, "own top security trashed");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "opponent's top security trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT25-038"))
            .expect("シャッコウモン");
        assert_eq!(
            me.stack().len(),
            3,
            "both DNA sources merged under the top (§8-2)"
        );
    }

    // Inherited (buried Shakkoumon): an effect removing from the OWN security → -4000 to one
    // opponent Digimon for the turn; [Once Per Turn] caps the second removal.
    #[test]
    fn inherited_debuffs_on_own_security_removal_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &SEC_TRASHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].battle.push(inst(5, &["BT25-038", "T-OPP"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            15000 - 4000,
            "the inherited box debuffed -4000"
        );
        // Second removal in the same turn: the OPT key is spent — no decision, no second debuff.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "[Once Per Turn]: the box does not fire again"
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 15000 - 4000);
    }
}
