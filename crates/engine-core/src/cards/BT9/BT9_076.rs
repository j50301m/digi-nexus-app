//! BT9-076 Maycrackmon: Vicious Mode（メイクラックモン：ヴィシャスモード） — Purple/Yellow Digimon, Lv.5, DP 6000, play cost 6, Ultimate,
//! [Unknown], Unknown.
//! Digivolve: Purple/Yellow Lv.4: Cost 4.
//! Effect: [On Play][When Digivolving] You may trash 1 card in your hand. If you trash a purple card,
//!         delete 1 of your opponent's level 3 Digimon. If you trash a yellow card, 1 of your
//!         opponent's Digimon gets -3000 DP for the turn.
//! Inherited: [On Deletion] If this Digimon has 2 or more colors, gain 2 memory.
//! Security: (none)
//!
//! - colours: purple + yellow (a 2-colour Digimon); the printed cost-area line is a Purple/Yellow
//!   Lv.4 line.
//! - effect[0] `[On Play][When Digivolving]` (ONE box on BOTH triggers — registered as the same `run`
//!   on `When::OnPlay` and `When::WhenDigivolving`; they're separate trigger events, never the M4
//!   single-OPT-key pattern since there's no `[Once Per Turn]`): a single optional "you may trash 1
//!   hand card" → labeled yes/no gate, then trash 1 hand card (`Op::TrashFromHand`). Then, based on
//!   the TRASHED card's colours: a PURPLE card ⇒ delete 1 opponent level-3 Digimon (`Op::Delete`); a
//!   YELLOW card ⇒ 1 opponent Digimon −3000 DP for the turn (`Op::ModifyDp { −3000, ThisTurn }`).
//!   Q1869: a card that is BOTH purple AND yellow triggers BOTH branches (a 2-colour card counts as
//!   both colours). Each branch's pick is mandatory-if-target-exists (skipped if no valid target).
//! - inherited box (`ActiveAt::Inherited`): `[On Deletion]` — if the deleted Digimon has ≥2
//!   effective colors at deletion, gain 2 memory (Q1868).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_076::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_076::DP_PICK;
use crate::decision::prompt::catalog::bt9_076::TRASH_GATE;
use crate::decision::prompt::catalog::bt9_076::TRASH_PICK;

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.own_hand().is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TRASH_GATE, |ctx| {
        let opts: Vec<CardId> = ctx.game.own_hand().to_vec();
        let Some(&hand_index) = ctx.pick_from_cards_prompt(opts, 1, 1, &TRASH_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        // Read the trashed card's colours BEFORE the trash op applies (Q1869: a 2-colour card is both).
        let Some(trashed) = ctx.game.own_hand().get(hand_index) else {
            return Ok(Outcome::Nothing);
        };
        let Some(def) = ctx.registry.get(trashed) else {
            return Ok(Outcome::Nothing);
        };
        let is_purple = def.printed_colors().contains(&Color::Purple);
        let is_yellow = def.printed_colors().contains(&Color::Yellow);
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: p,
                indices: vec![hand_index],
            }],
            move |ctx, applied| {
                if applied.count(0) == 0 {
                    return Ok(Outcome::Nothing);
                }
                if is_purple
                    && let Some(iid) = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().min_level(3).max_level(3),
                        false,
                        &DELETE_PICK,
                    )?
                {
                    return Ok(Outcome::then_sequence(
                        vec![Op::Delete { iid }],
                        move |ctx, _| yellow_debuff(ctx, is_yellow),
                    ));
                }
                yellow_debuff(ctx, is_yellow)
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn yellow_debuff(ctx: &Ctx, is_yellow: bool) -> RunResult {
    if is_yellow
        && let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -3000,
            duration: Duration::ThisTurn,
        }]));
    }
    Ok(Outcome::Nothing)
}

fn inherited_on_deletion_two_color_memory(ctx: &Ctx) -> RunResult {
    let Some(facts) = ctx.acting_card_facts() else {
        return Ok(Outcome::Nothing);
    };
    let two_color = facts.colors.len() >= 2;
    if !two_color {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-076",
    name: "メイクラックモン：ヴィシャスモード",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Purple, Color::Yellow],
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may trash 1 card in your hand. If you trash a purple card, delete 1 of your opponent’s level 3 Digimon. If you trash a yellow card, 1 of your opponent’s Digimon gets -3000 DP for the turn.",
                "【登場時】【進化時】自分の手札を1枚破棄できる。破棄したカードが紫なら、Lv.3の相手のデジモン1体を消滅させる。黄なら、このターンの間、相手のデジモン1体をDP-3000。",
                "【登場時】【進化時】可廢除我方手牌1張。廢除的卡片若是紫色，消滅對方1隻Lv.3的數碼寶貝。若是黃色，在這個回合，對方1隻數碼寶貝的DP值-3000。",
                "【登场时】【进化时】可以丢弃我方的1张手牌。若丢弃的为紫色卡牌，则消灭对方1只Lv.3的数码宝贝。若丢弃的为黄色卡牌，本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon has 2 or more colors, gain 2 memory.",
                "【消滅時】このデジモンが2色以上だったとき、メモリー+2。",
                "【消滅時】此數碼寶貝曾有2色以上時，記憶體+2。",
                "【消灭时】当此数码宝贝的颜色为2种或更多时，内存值+2。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_two_color_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_HAND: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YELLOW_HAND: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PY_HAND: CardDef = CardDef {
        number: "T-PY",
        name: "Purpleyellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow], // both → Q1869 both branches
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The Lv.4 base Maycrackmon digivolves from.
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // A 2-colour carrier top (loses combat easily, DP 1000).
    static TWO_COLOR_TOP: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A stronger opponent Digimon to kill the 2-colour carrier in combat.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // [On Play]: trash a purple card → delete an opponent level-3 Digimon.
    #[test]
    fn on_play_trash_purple_deletes_lv3() {
        let reg = Registry::new(vec![&CARD, &PURPLE_HAND, &OPP_LV3, &OPP_LV4]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-076".into(), "T-PUR".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash purple
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // the lv3
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PUR"),
            "the purple card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent level-3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 stays"
        );
    }

    // [On Play]: trash a yellow card → an opponent Digimon gets -3000 DP (deletes a 2000-DP target).
    #[test]
    fn on_play_trash_yellow_minus_3000() {
        // A 2000-DP opponent that drops to -1000 (§17 deletes a Digimon at ≤0 DP).
        static OPP_2000: CardDef = CardDef {
            number: "T-O2K",
            name: "Weakmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YELLOW_HAND, &OPP_2000]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-076".into(), "T-YEL".into()];
        g.players[1].battle.push(inst(10, &["T-O2K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YEL"),
            "the yellow card was trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP target dropped to ≤0 and died"
        );
    }

    // Q1869: a 2-colour (purple AND yellow) trashed card triggers BOTH branches.
    #[test]
    fn on_play_trash_two_color_triggers_both() {
        let reg = Registry::new(vec![&CARD, &PY_HAND, &OPP_LV3, &OPP_LV4]);
        let mut g = base();
        g.players[0].hand = vec!["BT9-076".into(), "T-PY".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // lv3 → delete (purple branch)
        g.players[1].battle.push(inst(11, &["T-O4"])); // -3000 DP target (yellow branch)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut delete_done = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    // first digimon pick = purple-branch delete (lv3 = iid 10); second = yellow -3000 (iid 11).
                    if !delete_done {
                        delete_done = true;
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        assert!(e.game().players[0].trash.iter().any(|c| c == "T-PY"));
                        assert!(
                            e.game().players[1].battle.iter().all(|i| i.iid != 10),
                            "purple deletion before yellow choice"
                        );
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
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
            "purple branch deleted the lv3"
        );
        // yellow branch applied -3000 to iid 11 (5000 → 2000): still alive but boosted-down.
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            2000,
            "yellow branch gave -3000 DP (5000 → 2000)"
        );
    }

    // effect[2] inherited [On Deletion]: a 2-colour Digimon over a buried Maycrackmon dies → +2
    // memory (the BT9-074 sibling box).
    #[test]
    fn inherited_two_color_deletion_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR_TOP, &ATTACKER]);
        let mut g = base();
        g.turn_count = 3;
        g.memory = 0;
        // p0's 2-colour Champion (1000 DP) over a buried Maycrackmon attacks p1's 3000 Digimon → dies.
        g.players[0].battle.push(inst(1, &["BT9-076", "T-2C"]));
        let mut def = inst(10, &["T-ATK"]);
        def.suspended = true; // §6-1: only a SUSPENDED opponent Digimon is a legal attack target
        g.players[1].battle.push(def);
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 2-colour attacker died"
        );
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "≥2 colours on deletion → +2 memory"
        );
    }

    // [When Digivolving] also fires the same box (trash purple → delete lv3).
    #[test]
    fn when_digivolving_also_fires() {
        let reg = Registry::new(vec![&CARD, &BASE4, &PURPLE_HAND, &OPP_LV3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT9-076".into(), "T-PUR".into()];
        g.players[0].deck = vec!["T-PUR".into(); 3];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let decision = e.decision().expect("d").clone();
            r = match decision.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseMode { .. }
                    if decision.prompt.intent == PickIntent::DigivolveCost =>
                {
                    e.answer_choice(Answer::Number(0))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] purple → deleted lv3"
        );
    }
}
