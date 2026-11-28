//! BT5-058 Argomon（アルゴモン） — Green Digimon, Lv.6, DP 11000, play cost 13, Mega, [Mutant], Virus.
//! Digivolve: Green Lv.5: Cost 4.
//! Effect: ＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand,
//!         you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)
//!         [When Digivolving] Suspend all of your opponent's Tamers.
//!         [All Turns] Your opponent's Tamers don't unsuspend.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_058::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt5_058::SUSPEND_PICK;

fn digisorption_2(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 2, &SUSPEND_GATE, &SUSPEND_PICK)
}

// [When Digivolving] Suspend all of your opponent's Tamers.
fn suspend_all_opponent_tamers(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let targets: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .map(|inst| inst.iid())
        .collect();
    let ops = Simultaneous::Suspend { targets }.into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

// [All Turns] recipient: an opponent's Tamer. `Scope::OpponentInstanceMatching` already gates the
// opponent side; this just identifies Tamers.
fn is_opponent_tamer(def: &FieldCard<'_>, _inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_tamer()
}
pub static CARD: CardDef = CardDef {
    number: "BT5-058",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    properties: &[Property::Digisorption(-2)],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(is_opponent_tamer),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Unsuspend)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend all of your opponent's Tamers.",
                "【進化時】相手のテイマー全てをレストさせる。",
                "【進化時】使對方全體馴獸師休息。",
                "【进化时】将对方所有的驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)",
                "≪吸収進化-2≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-2する）",
                "《吸收進化-2》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-2）",
                "《吸收进化-2》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-2）",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption_2(ctx),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_all_opponent_tamers(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Green Lv.5 source (digivolves into Argomon).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000), // explicit DP — this card is also used as a real battle target, not just deck padding
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving a Green Lv.5 into Argomon suspends all of the opponent's
    // Tamers. (Also exercises the ＜Digisorption＞ window being declined.)
    #[test]
    fn when_digivolving_suspends_all_opponent_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 13;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"], false)); // the source
        g.players[0].hand = vec!["BT5-058".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(stack_of(10, &["T-OTM"], false)); // opponent Tamer A
        g.players[1].battle.push(stack_of(11, &["T-OTM"], false)); // opponent Tamer B
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // ＜Digisorption -2＞ window: decline (no other Digimon to suspend anyway).
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }

    // box #0 [WouldDigivolve] ＜Digisorption -2＞: accepting the gate suspends 1 of your Digimon and
    // reduces the digivolve's memory cost by 2.
    #[test]
    fn digisorption_suspends_and_reduces_cost_by_two() {
        let reg = Registry::new(vec![&CARD, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // the memory marker clamps to [-10, 10] — start at the ceiling
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"], false)); // the digivolve source
        g.players[0].battle.push(stack_of(2, &["T-FILL"], false)); // the digisorption suspend cost
        g.players[0].hand = vec!["BT5-058".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into ＜Digisorption -2＞
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // suspend the filler
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the digisorption cost suspended the filler"
        );
        assert_eq!(
            c.memory, 8,
            "the digivolve cost (4) was reduced by 2, so memory 10 → 8"
        );
    }

    // [All Turns] opponent's Tamers don't unsuspend: a suspended opponent Tamer stays suspended
    // through the opponent's unsuspend phase while Argomon is in play.
    #[test]
    fn opponent_tamers_dont_unsuspend() {
        let reg = Registry::new(vec![&CARD, &OPP_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn; Argomon (p0) in play
        g.players[0].battle.push(stack_of(1, &["BT5-058"], false));
        // The opponent's Tamer carries the Unsuspend restriction while Argomon is live.
        g.players[1].battle.push(stack_of(10, &["T-OTM"], true));
        assert!(
            crate::collect_modifiers(&g, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "opponent's Tamer is under a can't-unsuspend restriction"
        );
        // A friendly (p0) Tamer of the same card is NOT affected (the scope is opponent-side).
        g.players[0].battle.push(stack_of(11, &["T-OTM"], true));
        assert!(
            !crate::collect_modifiers(&g, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "your own Tamer is unaffected"
        );
    }
}
