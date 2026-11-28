//! BT12-075 Psychemon（サイケモン） — Digimon / Purple / Lv.3 / DP 2000 / play 4
//! digivolve: Purple Lv.2: cost 0 · [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//! [Special Play Condition] DigiXros -2: 1 Digimon card w/＜Save＞ in text
//! Form: Rookie · Attribute: Data · Traits: [Reptile]
//! [Effect] [On Play] You may return 1 Digimon card with ＜Save＞ in its text from under one of your
//!          Tamers to your hand.
//!          [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! - digivolve special line: from a Lv.2 SOURCE that prints ＜Save＞, cost 0.
//!
//! References: §4-23.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_075::RETURN_GATE;
use crate::decision::prompt::catalog::bt12_075::RETURN_PICK;

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidate (tamer_iid, stack_index, card): a ＜Save＞-text Digimon below a Tamer's top.
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for tamer in ctx.game.battle(p) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, tamer.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (si, source_id, d) in tamer.under_cards_with_ids(ctx.registry) {
            if d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::bt12_075::SAVE_TEXT.matches(&d)
            {
                cands.push((tamer.iid(), si, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let locations: Vec<_> = cands
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect();
        let Some(selected) = ctx
            .choose_under_locations_prompt(&locations, (1, 1), &RETURN_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnDigivolutionCardToHand {
            card: selected,
            to_deck_bottom: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If THIS Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print (a buried
    // digivolution card prints ＜Save＞), not just the top.
    if ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_075::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
    }) {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-075",
    name: "サイケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    prints_save: true, // prints the bare ＜Save＞ ([On Deletion] ＜Save＞)
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            prints_save: true,
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may return 1 Digimon card with ＜Save＞ in its text from under one of your Tamers to your hand.",
                "【登場時】自分のテイマーの下から、≪セーブ≫の記述があるデジモンカード1枚を手札に戻せる。",
                "【登場時】從我方馴獸師下面，將1張有記載《儲存》的數碼寶貝卡放回手牌。",
                "【登场时】可以从我方驯兽师的下方，将1张记述有《保存》的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static SAVE_DIGI: CardDef = CardDef {
        number: "T-SAVE",
        name: "Savemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_save_and_digixros_slot() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(CARD.digixros[0].materials[0].prints_save);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(2) && r.cost == 0)
        );
    }

    // [On Play]: a ＜Save＞-text Digimon sits under a Tamer → return it to hand.
    #[test]
    fn on_play_returns_under_tamer_save_to_hand() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGI, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-075".into()];
        // A Tamer (iid 1) with a ＜Save＞-text Digimon stored under it (below the Tamer top).
        g.players[0].battle.push(inst(1, &["T-SAVE", "T-TM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SAVE"),
            "the under-Tamer ＜Save＞ Digimon returned to hand"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-TM".to_string()],
            "the under-card left, the Tamer top remains"
        );
    }

    // effect[1] [On Deletion]: ＜Save＞ Psychemon under a Tamer.
    #[test]
    fn on_deletion_saves_under_tamer() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-075"]));
        g.players[0].battle.push(inst(2, &["T-TM"]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-075"),
            "Psychemon Saved under the Tamer"
        );
    }

    // Inherited [When Attacking][OPT]: a carrier that prints ＜Save＞ draws 1.
    #[test]
    fn inherited_draws_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGI, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-075", "T-SAVE"]));
        g.players[0].deck = vec!["DRAWME".into()];
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "DRAWME"),
            "carrier prints ＜Save＞ → drew"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-075".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let before = g.players[0].hand.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            c.players[0].hand.len() > before
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
