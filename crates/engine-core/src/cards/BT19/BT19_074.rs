//! BT19-074 Beelzemon: Blast Mode ACE（ベルゼブモン：ブラストモードACE） — Digimon / Purple / Lv.7 / DP 15000 / play 8 / Mega / Virus /
//!   [Demon Lord].
//! Digivolve: Purple Lv.6: Cost 5.
//! Special Digivolution Condition: [Digivolve] Lv.6 w/[Beelzemon] in name: Cost 4.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 6 or lower Digimon. If you have 10
//!     or more cards in your trash, instead delete 1 of your opponent's Digimon.
//!   [When Attacking] [Once Per Turn] By returning 10 non-Digi-Egg cards from your trash to the top of
//!     the deck, trash your opponent's top security card.
//! [Special Rule] ＜Overflow (-5)＞
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0] `{Hand}[Counter] ＜Blast Digivolve＞`: at counter timing, digivolve a legal source into
//!   this card for cost 0 (the ST17-08 idiom).
//!
//! - effect[1] `[On Play]`+`[When Digivolving]` (one body): delete 1 opp Lv≤6 Digimon, OR — if you have
//!   ≥10 cards in trash — instead delete 1 opp Digimon of ANY level (the wider target pool). Mandatory
//!   single pick (skipped only when the chosen pool is empty).
//!
//! References: §15-7, §15-7-3, §15-7-5, §16-26, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_074::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_074::RETURN_GATE;
use crate::decision::prompt::catalog::bt19_074::RETURN_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT19-074");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining = decline the counter.
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opp Lv≤6 Digimon, or — with ≥10 trash — instead 1 opp
/// Digimon of any level.
fn on_play_or_digivolve_delete(ctx: &Ctx) -> RunResult {
    let trash_ten = ctx.game.trash_len(ctx.controller) >= 10;
    // "instead delete 1 of your opponent's Digimon" widens the pool to ANY level.
    let filter = if trash_ten {
        Filter::opponent_digimon()
    } else {
        Filter::opponent_digimon().max_level(6)
    };
    let Some(target) = ctx.pick_digimon_prompt(filter, false, &DELETE_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[When Attacking][Once Per Turn]`: by returning 10 non-Digi-Egg trash cards to the deck top, trash
/// the opponent's top security card.
const WHEN_ATTACKING_RETURN_TEN_STAGES: EffectStage = EffectStage::If {
    condition: |_ctx, _| {
        // The non-Digi-Egg trash cards (the §15-7 cost candidates), with their trash indices.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: |d| d.printed_card_type() != CardType::DigiEgg,
            count: CostCardCount::Exact(10),
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Top,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let opp = 1 - p;

            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: opp,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-074",
    name: "ベルゼブモン：ブラストモードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.6 w/[Beelzemon] in name: Cost 4.
        DigivolveReq {
            name: Some("ベルゼブモン"),
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_LORD],
    // §2-3-1-4: "ACE" is a name suffix, not part of the name — also match "Beelzemon: Blast Mode".
    also_named: &["ベルゼブモン：ブラストモード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "[手札]【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "[手札]【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 6 or lower Digimon. If you have 10 or more cards in your trash, instead delete 1 of your opponent's Digimon.",
                "【登場時】【進化時】Lv.6以下の相手のデジモン1体を消滅させる。自分のトラッシュが10枚以上なら、代わりに相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.6以下的數碼寶貝。若我方廢卡區的卡片10張以上，則替換成消滅對方1隻數碼寶貝。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.6的数码宝贝。若我方的废弃区中有10张或更多卡牌，则改为消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By returning 10 non-Digi-Egg cards from your trash to the top of the deck, trash your opponent's top security card.",
                "【アタック時】[ターンに1回]自分のトラッシュから、デジタマカード以外のカード10枚をデッキの上に戻すことで、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］從我方廢卡區中，將10張數碼蛋卡以外的卡片放回卡組上面，並從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]可从我方的废弃区中，将10张数码蛋卡牌以外的卡牌放回到卡组最上方，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve_delete(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_RETURN_TEN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC6: CardDef = CardDef {
        number: "T-SRC6",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opponent Lv.6 (deletable by default) and a Lv.7 (only with ≥10 trash).
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_name_line_and_ace_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(5)));
        assert!(
            CARD.also_named.contains(&"ベルゼブモン：ブラストモード"),
            "ACE suffix-stripped alias"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ベルゼブモン") && r.level == Some(6) && r.cost == 4)
        );
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: a legal Lv.6 source blast-digivolves into
    // Beelzemon: Blast Mode ACE for free, during an opponent's attack.
    #[test]
    fn blast_digivolve_into_self() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP6]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — a counter window during their attack
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = -10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC6"])); // a Lv.6 purple blast source
        g.players[0].hand = vec!["BT19-074".into()];
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut blasted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. }
                    if e.decision().unwrap().prompt.intent == PickIntent::DigivolveCost =>
                {
                    let selected = labels
                        .iter()
                        .position(|label| label.en.contains("Beelzemon"))
                        .expect("the original printed condition is offered");
                    e.answer_choice(Answer::Number(selected as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [When Digivolving] delete follow-up (fired by the blast itself): target the
                // opponent's attacking Digimon (iid 10).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            r,
            StepResult::Idle,
            "the complete counter and attack resolved"
        );
        assert!(blasted, "the blast source was offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT19-074"),
            "blast-digivolved into Beelzemon: Blast Mode ACE"
        );
    }

    // effect[1] [On Play] with <10 trash: same delete body as [When Digivolving], driven by a direct
    // hand play; only an opp Lv≤6 is deletable.
    #[test]
    fn on_play_deletes_le6_when_trash_under_ten() {
        let reg = Registry::new(vec![&CARD, &OPP6, &OPP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-074".into()];
        g.players[0].trash = vec!["T-FILL".into(); 3]; // <10 → Lv≤6 only
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[1].battle.push(inst(11, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the Lv≤6 is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opp was deleted by [On Play]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.7 opp untouched"
        );
    }

    // [When Digivolving] with <10 trash: only an opp Lv≤6 is deletable (the Lv.7 is not a candidate).
    #[test]
    fn when_digivolving_deletes_le6_when_trash_under_ten() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP6, &OPP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC6"])); // purple Lv.6 source (the single cost-5 line)
        g.players[0].hand = vec!["BT19-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(); 3]; // <10 → Lv≤6 only
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[1].battle.push(inst(11, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-SRC6 matches both the Purple Lv.6 (cost 5) and [Beelzemon]-name (cost 4) lines —
                // answer the digivolve cost-line choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the Lv≤6 is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.7 opp untouched"
        );
    }

    // ≥10 trash widens the pool: the Lv.7 opp becomes a deletable target.
    #[test]
    fn ten_trash_widens_delete_to_any_level() {
        let reg = Registry::new(vec![&CARD, &SRC6, &OPP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC6"]));
        g.players[0].hand = vec!["BT19-074".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into(); 10]; // ≥10 → any level
        g.players[1].battle.push(inst(11, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-SRC6 matches both digivolve lines — answer the cost-line choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.7 opp deleted (≥10 trash)"
        );
    }

    // [When Attacking][OPT]: return 10 non-Digi-Egg trash cards to the deck top (a Digi-Egg in trash is
    // NOT eligible) → trash the opponent's top security.
    #[test]
    fn when_attacking_returns_ten_then_trashes_security() {
        let reg = Registry::new(vec![&CARD, &OPP6, &FILLER, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-074"])); // attacker (not played this turn)
        // 10 non-egg cards + 1 Digi-Egg (the egg must NOT be eligible).
        g.players[0].trash = vec!["T-FILL".into(); 10];
        g.players[0].trash.push("T-EGG".into());
        let deck_before = g.players[0].deck.len();
        g.players[1].battle.push(inst(10, &["T-OPP6"])); // a suspended target so the attack is legal
        g.players[1].battle[0].suspended = true;
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                // The forced "choose 10 of the 10 non-egg cands" (indices 0..10, the egg is excluded).
                DecisionKind::ChooseCards { max, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..max as usize).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed (2 → 1)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 10,
            "10 cards returned to the deck top"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the Digi-Egg stayed in trash (not eligible)"
        );
    }

    // §15-7-5: an empty opponent security stack is the benefit being empty — the cost's gate is still
    // offered, the 10 cards really go back to the deck, and no "processing condition unmet" is reported.
    #[test]
    fn the_return_gate_is_offered_with_an_empty_opponent_security() {
        let reg = Registry::new(vec![&CARD, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-074"]));
        g.players[0].trash = vec!["T-FILL".into(); 10];
        let deck_before = g.players[0].deck.len();
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[1].battle[0].suspended = true;
        // p1's security stack is empty — nothing to trash.
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            saw_gate |= d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(RETURN_GATE.text())
                && d.prompt.intent == PickIntent::MayActivate;
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { max, .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..max as usize).collect()),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert!(saw_gate, "the return gate was still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 10,
            "the cost was really paid (10 cards to the deck top)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-3: with only 9 non-egg trash cards (+ a Digi-Egg), the cost is unpayable → never offered.
    #[test]
    fn return_cost_not_offered_below_ten_non_egg() {
        let reg = Registry::new(vec![&CARD, &OPP6, &FILLER, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-074"]));
        g.players[0].trash = vec!["T-FILL".into(); 9];
        g.players[0].trash.push("T-EGG".into()); // 10 total but only 9 non-egg
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[1].battle[0].suspended = true;
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "the unpayable cost is never offered"
            );
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "the opponent's security is untouched"
        );
    }
}
