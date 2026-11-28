//! EX8-019 Penguinmon（ペンモン） — Digimon / Blue·Yellow / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine /
//!   [Avian]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Hiyarimon]: Cost 0.
//! [Effect]
//!   [Your Turn] When this Digimon would digivolve into a Digimon card with the [Ice-Snow] trait,
//!     reduce the digivolution cost by 1.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [When Attacking] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.
//! [Security] (none)
//! Q&A:
//!   Q3881 — the `[Your Turn]` cost-reduction does NOT trigger while this card is in the BREEDING
//!           area and would digivolve there. Enforced by the zone gate — NOT by
//!           `active_at: ActiveAt::Top`, as this note used to claim: the top card of a BREEDING
//!           stack is `Top` too, so the reduction did apply there.
//!
//! - digivolve: §4-24 printed Blue/Yellow Lv.2 = two single-colour OR lines; the special line
//!   "[Digivolve] [Hiyarimon]: Cost 0" = a bare-bracket EXACT-name line (`name_exact`).
//! - `[Your Turn]` cost cut = the `digivolve_cost_mods` mechanism (a `DigivolveCostMod` on the SOURCE's
//!   top card, applied inside `Sim::digivolve_costs`), NOT an effect. `applies` = the TARGET hand card
//!   carries [Ice-Snow]; `active_at: ActiveAt::Top`; `turn: YourTurn` (Q3881's breeding exclusion
//!   is the zone gate, not `active_at`).
//! - `rule_traits: ["氷雪型"]` (§A7 (Rule) Trait: this card counts as having the [Ice-Snow] type).
//! - inherited `[When Attacking]` (mandatory, no OPT): 1 opponent Digimon gains ＜Security A. -1＞ until
//!   the end of THEIR turn — `Op::GrantKeyword { Kw::SecurityAttack(-1), until_their_turn_end }`
//!   (EX6-024 idiom). Mandatory single pick; no candidate ⇒ no prompt.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_019::SEC_DEBUFF_PICK;

/// The TARGET hand card carries [Ice-Snow] — the cost-cut predicate.
fn into_ice_snow(def: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex8_019::TRAIT_EXACT_1.matches(&def)
}

/// Inherited `[When Attacking]`: give 1 opponent Digimon ＜Security A. -1＞ until the end of their turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-019",
    name: "ペンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Hiyarimon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ヒヤリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::LIBERATOR],
    rule_traits: &["氷雪型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.",
            "【アタック時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
            "【攻擊時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
            "【攻击时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: into_ice_snow,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.2 base to digivolve Penguinmon from.
    static B2: CardDef = CardDef {
        number: "T-B2",
        name: "Bluetwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An [Ice-Snow] Lv.4 hand card to digivolve INTO (printed digivolve: 2 from Lv.3).
    static ICE4: CardDef = CardDef {
        number: "T-ICE4",
        name: "Icefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A NON-[Ice-Snow] Lv.4 hand card (same printed line) — the negative control.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A blue Lv.4 host so Penguinmon's inherited box is live (buried under-card).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [Your Turn]: digivolving Penguinmon's source INTO an [Ice-Snow] card costs 1 less.
    // Revert-proof: the [Ice-Snow] target pays 2-1=1; the non-[Ice-Snow] control pays full 2.
    #[test]
    fn digivolve_into_ice_snow_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &B2, &ICE4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B2", "EX8-019"])); // Penguinmon on top (the SOURCE)
        g.players[0].hand = vec!["T-ICE4".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "one discounted line ⇒ forced"
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 1,
            "cost 2 − 1 = 1 paid"
        );
    }

    // Negative: digivolving into a NON-[Ice-Snow] card pays the full printed cost 2 (no discount).
    #[test]
    fn digivolve_into_non_ice_snow_pays_full() {
        let reg = Registry::new(vec![&CARD, &B2, &PLAIN4, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B2", "EX8-019"]));
        g.players[0].hand = vec!["T-P4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 2,
            "full cost 2, no discount"
        );
    }

    // Inherited [When Attacking]: 1 opponent Digimon gains ＜Security A. -1＞ until their turn ends.
    #[test]
    fn inherited_when_attacking_grants_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &FILL]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["EX8-019", "T-HOST"])]; // Penguinmon buried → inherited live
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "the chosen opponent Digimon has ＜Security A. -1＞"
        );
    }
}
