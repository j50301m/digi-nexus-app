//! BT17-062 Dorumon（ドルモン） — Digimon / Purple·Black / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Beast]·[X Antibody]·[SoC].
//! Digivolve: Purple·Black Lv.2: Cost 1.
//! [Effect] [Special Digivolution Condition] [Digivolve] [Dorimon]: Cost 0
//!   [When Attacking] If [Kosuke Kisakata] is in this Digimon's digivolution cards and your opponent
//!     has a level 6 or higher Digimon, this Digimon may digivolve into [Dorugoramon] in the hand for
//!     a digivolution cost of 4, ignoring its digivolution requirements.
//! [Inherited] ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)

use crate::card_query::catalog::bt17_062 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_062::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_062::DIGIVOLVE_PICK;

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // (a) [Kosuke Kisakata] among THIS Digimon's digivolution cards (the under-cards, below the top).
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let kosuke_under = inst
        .under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_1.matches(&d));
    if !kosuke_under {
        return Ok(Outcome::Nothing);
    }
    // (b) the opponent has a level 6 or higher Digimon.
    let opp_has_lv6 = !ctx
        .all_digimons(Filter::opponent_digimon().min_level(6))
        .is_empty();
    if !opp_has_lv6 {
        return Ok(Outcome::Nothing);
    }
    // The hand [Dorugoramon] candidates (a "may digivolve into [Dorugoramon] in the hand", reqs ignored).
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_062::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_DORUGORAMON.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::Specified(4),
            requirements: crate::effect_evolution::catalog::bt17_062::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-062",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dorimon]: Cost 0 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ドリモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If [Kosuke Kisakata] is in this Digimon's digivolution cards and your opponent has a level 6 or higher Digimon, this Digimon may digivolve into [Dorugoramon] in the hand for a digivolution cost of 4, ignoring its digivolution requirements.",
            "【アタック時】このデジモンの進化元に「象潟講介」があり、Lv.6以上の相手のデジモンがいるなら、このデジモンを手札の「ドルゴラモン」に進化条件を無視して進化コスト4で進化できる。",
            "【攻擊時】若此數碼寶貝的進化元中有「象潟講介」，且場上存在對方Lv.6以上的數碼寶貝，此數碼寶貝可無視進化條件耗費進化消耗值4進化成手牌中的「多路戰龍獸」。",
            "【攻击时】若此数码宝贝的进化源中存在“象泻讲介”，且对方场上存在Lv.6或更高等级的数码宝贝，则可以无视进化条件支付4费用将此数码宝贝进化成手牌中的“多路战龙兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOSUKE: CardDef = CardDef {
        number: "T-KOS",
        name: "象潟講介",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DORUGORAMON: CardDef = CardDef {
        number: "T-DGR",
        name: "ドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        // A real Dorugoramon line wouldn't accept a Lv.3 source — but the op ignores reqs.
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    // [When Attacking] with Kosuke under + opponent Lv6 → digivolve into hand [Dorugoramon] (cost 4).
    #[test]
    fn when_attacking_digivolves_into_dorugoramon() {
        let reg = Registry::new(vec![&CARD, &KOSUKE, &DORUGORAMON, &OPP6]);
        let mut g = base_game();
        // Dorumon with Kosuke as a digivolution card.
        g.players[0].battle.push(inst(1, &["T-KOS", "BT17-062"]));
        g.players[0].hand = vec!["T-DGR".into()];
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        let mut e = Engine::new(g, &reg);
        // Declare an attack with Dorumon (iid 1) on the player.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-DGR"),
            "Dorumon digivolved into [Dorugoramon] from hand (reqs ignored, cost 4)"
        );
    }

    // No Kosuke under → the [When Attacking] does nothing.
    #[test]
    fn when_attacking_without_kosuke_does_nothing() {
        let reg = Registry::new(vec![&CARD, &DORUGORAMON, &OPP6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT17-062"]));
        g.players[0].hand = vec!["T-DGR".into()];
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-062"),
            "no Kosuke under → no digivolve"
        );
    }

    // Inherited ＜Reboot＞ granted to the carrier while Dorumon is a digivolution card.
    #[test]
    fn inherited_grants_reboot_to_carrier() {
        let reg = Registry::new(vec![&CARD, &OPP6]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT17-062", "T-OPP6"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }
}
