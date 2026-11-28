//! BT12-077 Arresterdramon（アレスタードラモン） — Digimon / Purple / Lv.4 / DP 5000 / play 6
//! digivolve: Purple Lv.3: cost 2 · [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/＜Save＞ in text
//! Form: Champion · Attribute: Vaccine · Traits: [Dragon]
//! [Effect] [When Digivolving] If this Digimon has 2 or more digivolution cards, this Digimon gains
//!          ＜Rush＞ for the turn.
//!          [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.) Then, place 1
//!          Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.
//! [Inherited] [When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! - digivolve special line: from a Lv.3 SOURCE that prints ＜Save＞, cost 2.
//!
//! References: §4-23.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_077::PLACE_FROM_TRASH_PICK;
use crate::decision::prompt::catalog::bt12_077::PLACE_FROM_TRASH_TAMER;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if digivolution_card_count(ctx.game, &me) >= 2 {
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    match save_on_deletion_step(ctx)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            place_save_text_under_tamer(
                ctx,
                &PLACE_FROM_TRASH_PICK,
                &PLACE_FROM_TRASH_TAMER,
                &crate::card_query::catalog::bt12_077::SAVE_TEXT,
            )
        })),
        None => place_save_text_under_tamer(
            ctx,
            &PLACE_FROM_TRASH_PICK,
            &PLACE_FROM_TRASH_TAMER,
            &crate::card_query::catalog::bt12_077::SAVE_TEXT,
        ),
    }
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If THIS Digimon has ＜Save＞ in its text" — §4-23-2: its TOP card's own print (a buried
    // digivolution card prints ＜Save＞), not just the top.
    if ctx.self_iid.clone().is_some_and(|me| {
        crate::card_query::catalog::bt12_077::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me)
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
    number: "BT12-077",
    name: "アレスタードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    prints_save: true, // prints the bare ＜Save＞ ([On Deletion] ＜Save＞)
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[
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
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.) Then, place 1 Digimon card with ＜Save＞ in its text from your trash under 1 of your Tamers.",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）。その後、自分のトラッシュから、≪セーブ≫の記述があるデジモンカード1枚を自分のテイマーの下に置く。",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）。之後，從我方廢卡區中，將1張有記載《儲存》的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）。此后，从我方的废弃区中，将1张记述有《保存》的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon has 2 or more digivolution cards, this Digimon gains ＜Rush＞ for the turn.",
                "【進化時】このデジモンの進化元が2枚以上あるとき、このターンの間、このデジモンは≪速攻≫を得る。",
                "【進化時】此數碼寶貝的進化元卡有2張以上時，在這個回合，此數碼寶貝獲得《速攻》。",
                "【进化时】当此数码宝贝持有2张或更多进化源时，本回合中，此数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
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
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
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
    static BIGOPP: CardDef = CardDef {
        number: "BIGOPP",
        name: "Bigopp",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn prints_save_and_save_digivolve_line() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(3) && r.cost == 2)
        );
    }

    // [When Digivolving]: ≥2 digivolution cards → gains ＜Rush＞.
    #[test]
    fn when_digivolving_grants_rush_with_2_undercards() {
        let reg = Registry::new(vec![&CARD, &SRC3, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // stack [EGG, SRC3] then digivolve Arresterdramon on top → 2 digivolution cards under it.
        g.players[0].battle.push(inst(1, &["T-EGG", "T-S3"], false));
        g.players[0].hand = vec!["BT12-077".into()];
        g.players[0].deck = vec!["T-S3".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Purple") && labels[1].en.contains("Save"))
        );
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Rush),
            "≥2 undercards → ＜Rush＞"
        );
    }

    // [On Deletion]: ＜Save＞ this card under a Tamer, then place a ＜Save＞-text Digimon from trash too.
    #[test]
    fn on_deletion_save_then_place_from_trash() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGI, &TAMER, &BIGOPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Arresterdramon attacks a suspended bigger opp → loses → deleted → [On Deletion].
        g.players[0].battle.push(inst(1, &["BT12-077"], false));
        g.players[0].battle.push(inst(2, &["T-TM"], false)); // a Tamer destination
        g.players[0].trash = vec!["T-SAVE".into()]; // a ＜Save＞-text Digimon already in trash
        g.players[1].battle.push(inst(20, &["BIGOPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the ＜Save＞
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("the selected Tamer destination");
                    e.answer_choice(Answer::Indices(vec![0, host]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        // BOTH Arresterdramon (saved) and the trash ＜Save＞ Digimon end up under the Tamer.
        assert!(
            tamer.stack().iter().any(|x| x == "BT12-077"),
            "Arresterdramon saved under the Tamer"
        );
        assert!(
            tamer.stack().iter().any(|x| x == "T-SAVE"),
            "the trash ＜Save＞ Digimon placed under the Tamer"
        );
    }

    // effect[2] inherited [When Attacking][OPT]: a carrier that prints ＜Save＞ draws 1.
    #[test]
    fn inherited_draws_when_carrier_prints_save() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGI, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT12-077", "T-SAVE"], false));
        g.players[0].deck = vec!["T-EGG".into()];
        g.players[1].security = vec!["T-EGG".into()];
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
            e.committed().players[0].hand.iter().any(|x| x == "T-EGG"),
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
                    "BT12-077".to_string(),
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
