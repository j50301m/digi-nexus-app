//! BT20-039 Diatrymon（ディアトリモン） — Digimon / Green·Yellow (DUAL) / Lv.4 / DP 5000 / play cost 4 / Champion /
//!   Vaccine / [Ancient Bird]·[ACCEL].
//! Digivolve: Green·Yellow Lv.3: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[ACCEL] trait: Cost 2
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.
//! [Inherited]
//!   ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks
//!     security before the attack ends.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_039::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon (only an unsuspended one is a target).
fn suspend_one(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-039",
    name: "ディアトリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Green, Yellow]).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[ACCEL] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_BIRD, crate::TypeTrait::ACCEL],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon.",
            "【登場時】【進化時】相手のデジモン1体をレストさせる。",
            "【登場時】【進化時】使對方1隻數碼寶貝休息。",
            "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: suspends 1 opponent Digimon.
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-039".into()];
        g.players[0].deck = vec!["T-G3".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an unsuspended opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "opp suspended"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): suspends 1 opponent Digimon, via a real
    // digivolve.
    #[test]
    fn when_digivolving_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"], false));
        g.players[0].hand = vec!["BT20-039".into()];
        g.players[0].deck = vec!["T-G3".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "opp suspended"
        );
    }

    // Inherited ＜Piercing＞.
    #[test]
    fn inherited_piercing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-039", "T-OPP"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "inherited ＜Piercing＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
