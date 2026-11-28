//! EX8-033 Pumpkinmon（パンプモン） — Digimon / Yellow·Purple / Lv.5 / DP 6000 / play 6 / Ultimate / Data /
//!   [Puppet]/[NSo].
//! Digivolve: Yellow/Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
//!   PLUS [DNA Digivolve] Yellow Lv.4 + purple/red Lv.4: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 card with the [NSo] trait from your trash to the hand.
//!   [On Deletion] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Inherited]
//!   [On Deletion] ＜Recovery +1 ≪Deck≫＞ (Place the top card of your deck as your top security card.)
//! [Security] (none)
//!
//! - digivolve: printed Yellow/Purple Lv.4 line = §4-24 colour OR → two single-colour lines; the SDC
//!   trait line "Lv.4 w/[NSo] trait: Cost 3" = a trait-gated line (no colour); the DNA line
//!   "Yellow Lv.4 + purple/red Lv.4" — the RIGHT slot is a colour OR (purple OR red), and
//!   `DnaSourceSpec.color` is a SINGLE colour, so it expands to TWO `DnaReq`s (Yellow+Purple,
//!   Yellow+Red) — the EX6-062 4-way-DNA precedent for a colour-OR DNA slot.
//! - effect[0] `[On Play][When Digivolving]` (two entries): MANDATORY return of 1 [NSo]-trait card
//!   from trash to hand (`Op::MoveToHand{ zone: Trash }`; fizzles if none). Any card type with the
//!   [NSo] trait (Digimon / Tamer / Option).
//! - effect[1] `[On Deletion]` (`When::OnDeletion`, self-trigger): 1 opponent Digimon gets -4000 DP
//!   this turn (`Op::ModifyDp`); none → skipped.
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, self-trigger on the deleted carrier):
//!   ＜Recovery +1 ≪Deck≫＞ = `Op::ToSecurityFromDeck{ n: 1 }` for the controller — UNCONDITIONAL
//!   (no security-count gate). `ctx.controller` is the deleted carrier's controller.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_033::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex8_033::RETURN_TRASH;

/// "1 card with the [NSo] trait": any card type whose effective traits include [NSo].
fn nso_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex8_033::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play][When Digivolving]`: return 1 [NSo]-trait card from trash to hand (mandatory).
fn return_nso(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(nso_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((idx, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_TRASH)?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// `[On Deletion]`: 1 opponent Digimon gets -4000 DP for the turn (mandatory; none → skipped).
fn on_deletion_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited `[On Deletion]`: ＜Recovery +1 ≪Deck≫＞ — place the deck top as the top security card.
fn inherited_recovery(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-033",
    name: "パンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Yellow Lv.4 + purple/red Lv.4: Cost 0 — the OR right slot = two DnaReqs.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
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
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::NSO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【消滅時】ターン終了まで、相手のデジモン1体をDP-4000。",
                "【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【消灭时】直到回合结束为止，对方1只数码宝贝的DP-4000。",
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
                "[On Play] [When Digivolving] Return 1 card with the [NSo] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「NSo」を持つカード1枚を手札に戻す。",
                "【登場時】【進化時】從我方廢卡區中，將1張擁有「NSo」特徵的卡片放回手牌。",
                "【登场时】【进化时】从我方的废弃区中，将1张拥有“NSo”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞ (Place the top card of your deck as your top security card.)",
                "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）",
                "【消滅時】《復活+1《卡組》》（從我方卡組最上面將1張卡片放置在安全區上面）",
                "【消灭时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
                run: |ctx| return_nso(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_nso(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_debuff(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [NSo]-trait Lv.4 source for the trait SDC line.
    static NSO4: CardDef = CardDef {
        number: "T-NSO4",
        name: "バケモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // An [NSo]-trait card in trash for the return effect.
    static NSO_TRASH: CardDef = CardDef {
        number: "T-NSOT",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A bigger opponent Digimon that both survives Pumpkinmon's attack (deleting it) AND is the
    // -4000 target. Placed suspended so Pumpkinmon (6000) can attack it and lose (8000 > 6000).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A plain Lv.6 host (no effects of its own) — Pumpkinmon sits UNDER it as a digivolution card, so
    // Pumpkinmon's INHERITED [On Deletion] ＜Recovery +1 ≪Deck≫＞ is the only Recovery in play.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Shape: dual colour → single-colour OR lines; trait SDC line; DNA right slot expanded to 2 reqs.
    #[test]
    fn nso_egg_recovery_returns_to_egg_deck_instead_of_hand() {
        let egg = crate::cards::card("EX8-006").unwrap();
        let reg = Registry::new(vec![&CARD, egg]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 3;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![egg.number.into()];
        g.players[0].egg_deck = vec![egg.number.into()];
        g.ensure_card_ids();
        let copy = serde_json::to_value(&g.players[0].trash[0]).unwrap()["identity"]["cid"].clone();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let side = &e.committed().players[0];
        assert!(side.hand.is_empty());
        assert!(side.trash.is_empty());
        assert_eq!(
            serde_json::to_value(&side.egg_deck[0]).unwrap()["identity"]["cid"],
            copy
        );
    }

    // [On Play]: return the [NSo] card from trash to hand, leaving the junk.
    #[test]
    fn on_play_returns_nso() {
        let reg = Registry::new(vec![&CARD, &NSO_TRASH, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX8-033".into()];
        g.players[0].trash = vec!["T-JUNK".into(), "T-NSOT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NSOT"),
            "the [NSo] card returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "the junk card stayed in trash"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same [NSo] return on the other
    // trigger. The base is a plain Purple Lv.4 (no [NSo]) so only the printed Purple line matches
    // and no line choice is raised.
    #[test]
    fn when_digivolving_returns_nso() {
        static P4: CardDef = CardDef {
            number: "T-P4",
            name: "Purplefourmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NSO_TRASH, &JUNK, &P4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["EX8-033".into()];
        g.players[0].deck = vec!["T-P4".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-JUNK".into(), "T-NSOT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])], // the only [NSo] trash candidate
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NSOT"),
            "the [NSo] card returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "the junk card stayed in trash"
        );
        assert_eq!(c.memory, 6 - 4, "the printed Purple Lv.4 line cost 4");
    }

    // [On Deletion] (printed TOP box): Pumpkinmon (6000) as the active top attacks a suspended 8000
    // opponent, loses and is deleted ⇒ its printed [On Deletion] gives 1 opponent Digimon -4000 DP.
    // (The INHERITED ＜Recovery≫ box is DORMANT here — Pumpkinmon is the top, not a digivolution card —
    // so it is proven separately in `inherited_recovery_when_buried`.) Revert-proof for the debuff.
    #[test]
    fn on_deletion_debuffs() {
        let reg = Registry::new(vec![&CARD, &NSO4, &FOE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0; // our turn — Pumpkinmon attacks
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Pumpkinmon is the ACTIVE TOP (over an NSo Lv.4 base) so its printed [On Deletion] fires.
        g.players[0].battle.push(inst(1, &["T-NSO4", "EX8-033"]));
        g.players[0].deck = vec!["T-JUNK".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // suspended 8000 target
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        // Pumpkinmon attacks the suspended 8000 → it dies → fires its printed [On Deletion] debuff.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "Pumpkinmon was deleted in battle"
        );
        assert!(
            c.players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-4000))),
            "-4000 DP applied to the opponent's Digimon"
        );
    }

    // Inherited [On Deletion] ＜Recovery +1 ≪Deck≫＞: fires only while Pumpkinmon is a BURIED
    // digivolution card. A plain Lv.6 host sits on top of Pumpkinmon; the host is deleted (the whole
    // instance leaves) ⇒ the buried Pumpkinmon's inherited box places the deck top as a security card.
    // Revert-proof: strip the inherited effect and no security is added (`security.len()` stays put).
    #[test]
    fn inherited_recovery_when_buried() {
        let reg = Registry::new(vec![&CARD, &NSO4, &FOE, &HOST, &JUNK]);
        let mut g = Game::new();
        g.turn = 0; // our turn — the host attacks
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        // Pumpkinmon BURIED under a Lv.6 host (index 0 = bottom, last = top) so its INHERITED box is live.
        g.players[0].battle.push(inst(1, &["EX8-033", "T-HOST"]));
        g.players[0].deck = vec!["T-JUNK".into(); 3];
        g.players[0].security = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // suspended 8000 target
        g.players[1].battle[0].suspended = true;
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // The 6000 host attacks the suspended 8000 → the whole instance dies → the buried Pumpkinmon's
        // inherited ＜Recovery +1 ≪Deck≫＞ fires (the host itself has no [On Deletion]).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "the host + buried Pumpkinmon left in battle"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "inherited ＜Recovery +1 ≪Deck≫＞ added a security card from the buried Pumpkinmon"
        );
    }
}
