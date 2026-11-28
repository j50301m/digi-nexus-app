//! EX7-049 Metallicdramon（メタリックドラモン） — Black Digimon, Lv.6, DP 13000, play cost 13, Mega, Data, [Sky Dragon].
//! Digivolve: Black/Red Lv.5: Cost 5 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] [When Attacking] ＜De-Digivolve 4＞ 1 of your opponent's Digimon.
//!   [When Digivolving] None of your opponent's level 4 or lower Digimon can digivolve until the end of
//!     their turn.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, you may play 1 Digimon card with the [Rock Dragon] or [Earth Dragon] trait from your
//!     trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Whole-side period restrictions re-read recipients (§15-11-2-2/3).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_049::DEDIGIV_PICK;
use crate::decision::prompt::catalog::ex7_049::LEAVE_PLAY_GATE;

/// A [Rock Dragon] or [Earth Dragon] trait Digimon (the [All Turns] play payoff).
fn rock_or_earth_dragon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex7_049::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_049::TRAIT_EXACT_2.matches(&d))
}

/// `[On Play]`/`[When Attacking]`: ＜De-Digivolve 4＞ 1 opponent Digimon.
fn dedigivolve4(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 4,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn when_digivolving_lock(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: 0,
        restriction: Some(Restriction::Digivolve),
        max_digivolution_cards: None,
        max_level: Some(4),
        suspended: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[All Turns][Once Per Turn]` would-leave (not by your effects) → may play a [Rock Dragon]/[Earth
/// Dragon] Digimon from trash for free. Runs ops but does NOT prevent the leave.
fn when_would_leave(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "other than by your effects": skip when the leave was caused by the controller's OWN effect.
    if iid != me || by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], rock_or_earth_dragon, &LEAVE_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-049",
    name: "メタリックドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    // §4-24 dual-colour Black/Red Lv.5 cost 5 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SKY_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] ＜De-Digivolve 4＞ 1 of your opponent's Digimon.",
                "【登場時】【アタック時】相手のデジモン1体を≪退化4≫。",
                "【登場時】【攻擊時】將對方1隻數碼寶貝《退化4》。",
                "【登场时】【攻击时】将对方的1只数码宝贝《退化4》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] None of your opponent's level 4 or lower Digimon can digivolve until the end of their turn.",
                "【進化時】相手のターン終了まで、Lv.4以下の相手のデジモン全ては進化できない。",
                "【進化時】在對方回合結束前，對方Lv.4以下的數碼寶貝全數無法進化。",
                "【进化时】直到对方的回合结束为止，对方所有等级不高于Lv.4的数码宝贝无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, you may play 1 Digimon card with the [Rock Dragon] or [Earth Dragon] trait from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、自分のトラッシュから、特徴に「岩竜型」/「地竜型」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從我方廢卡區中，1張擁有「岩龍型」/「地龍型」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可以从我方的废弃区中，不支付费用登场1张拥有“岩龙型”/“地龙型”特征的数码宝贝卡牌。",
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
                run: |ctx| dedigivolve4(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve4(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_lock(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ROCK: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ROCK_DRAGON],
        ..CardDef::EMPTY
    };
    // The BLACK Lv.5 base the printed digivolve line requires.
    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An opponent Option whose [Main] deletes iid 1 — drives the WouldLeaveSelf box (BT19-041 idiom).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: ＜De-Digivolve 4＞ the chosen opponent.
    #[test]
    fn on_play_dedigivolves_opponent_by_4() {
        let reg = Registry::new(vec![&CARD, &OPP5, &UNDER]);
        let mut g = base_game();
        g.memory = 15; // above the play cost of 13
        g.players[0].hand = vec!["EX7-049".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-U", "T-U", "T-O5"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("still on the field");
        // §16-12 floor: de-digivolve stops popping once the top card is Lv.3 or lower — so "count 4"
        // only removes the single Lv.5 top here, leaving the two Lv.3 dv cards untouched.
        assert_eq!(
            foe.stack(),
            vec!["T-U".to_string(), "T-U".to_string()],
            "＜De-Digivolve 4＞ trashed the Lv.5 top, then halted at the Lv.3 floor"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-O5"));
    }

    // [When Attacking] (the same shared body): fires independently of the attack's own target.
    #[test]
    fn when_attacking_dedigivolves_opponent_by_4() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-049"], false));
        g.players[1]
            .battle
            .push(inst(20, &["T-U", "T-U", "T-O5"], false)); // the de-digivolve target
        g.players[1].battle.push(inst(22, &["T-O4"], true)); // suspended — the attack's own target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(22),
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("still on the field");
        assert_eq!(foe.stack(), vec!["T-U".to_string(), "T-U".to_string()]);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 22),
            "the 4000 DP attack target lost the battle to the 13000 DP attacker"
        );
    }

    // [When Digivolving]: locks each ≤Lv4 opponent Digimon from digivolving; a Lv.5 is NOT locked.
    // Revert-proof: the `max_level(4)` filter excludes the Lv.5.
    #[test]
    fn when_digivolving_locks_opponent_le4_from_digivolving() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP5, &BLACK5]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost of 5
        g.players[0].battle.push(inst(1, &["T-BLK5"], false));
        g.players[0].hand = vec!["EX7-049".into()];
        g.players[0].deck = vec!["T-BLK5".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(20, &["T-O4"], false)); // Lv.4 → locked
        g.players[1].battle.push(inst(21, &["T-O5"], false)); // Lv.5 → NOT locked
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 20, Restriction::Digivolve),
            "the Lv.4 opponent is locked from digivolving"
        );
        assert!(
            !crate::state::restriction_active(c, &reg, 21, Restriction::Digivolve),
            "the Lv.5 opponent is NOT locked"
        );
    }

    // [All Turns][Once Per Turn] would-leave NOT by your effect → play a [Rock Dragon]/[Earth Dragon]
    // from trash for free (the leave still proceeds).
    #[test]
    fn would_leave_by_opponent_plays_rock_dragon_from_trash() {
        let reg = Registry::new(vec![&CARD, &ROCK, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX7-049"], false));
        g.players[0].trash = vec!["T-ROCK".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Metallicdramon left the battle area (deleted)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ROCK")),
            "the [Rock Dragon] Digimon was played from trash for free"
        );
        // NOT `trash.is_empty()`: the deleted Metallicdramon itself lands in the trash too — only
        // T-ROCK specifically left it.
        assert!(!c.players[0].trash.iter().any(|x| x == "T-ROCK"));
    }

    // [All Turns] would-leave BY YOUR OWN EFFECT is excluded ("other than by your effects").
    #[test]
    fn would_leave_by_own_effect_is_not_offered_free_play() {
        let reg = Registry::new(vec![&CARD, &ROCK, &OPP_DELETE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-049"], false));
        g.players[0].trash = vec!["T-ROCK".into()];
        g.players[0].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "still deleted — this box never prevents"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ROCK"),
            "no free play offered — trash untouched"
        );
    }
}
