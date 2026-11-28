//! BT25-051 Grizzlymon（グリズモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Beast]/[Iliad]/[TS].
//! Digivolve: Green/Black Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] 1 of your Digimon with [Beast], [Animal] or [Sovereign], other
//!     than [Sea Animal], in any of its traits or the [Shaman] or [TS] trait gets +3000 DP until
//!     your opponent's turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon wins a battle, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: Q3377, Q6323-27, Q6324, Q6325, Q6326, Q6327, Q6337, §13-1-8-3, §14.

use crate::card_query::catalog::bt25_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_051::BUFF_PICK;

/// 「特徴に「獣」を含むか特徴「神人型」/「TS」を持つ」.
fn buff_target(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN)
        || d.matches_trait(&query::TRAIT_EXACT_2)
        || d.matches_trait(&query::TRAIT_EXACT_TS)
}

/// `[On Play]`/`[When Digivolving]`: +3000 DP until the opponent's turn ends to 1 of your
/// trait-matching Digimon (mandatory pick).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| buff_target(&d)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &BUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: t,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[All Turns][OPT]`: when this Digimon wins a battle, ＜Draw 1＞ (mandatory).
fn inherited_win_battle_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-051",
    name: "グリズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon wins a battle, ＜Draw 1＞.",
                "【お互いのターン】[ターン1回]このデジモンがバトルに勝ったとき、≪1ドロー≫。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，《1抽》。",
                "【双方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，《抽1张卡》。",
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
                "[On Play] [When Digivolving] 1 of your Digimon with [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits or the [Shaman] or [TS] trait gets +3000 DP until your opponent's turn ends.",
                "【登場時】【進化時】相手のターン終了まで、特徴に「獣」を含むか特徴「神人型」/「TS」を持つ自分のデジモン1体をDP+3000。",
                "【登場時】【進化時】在對方回合結束前，我方1隻含有「獸」特徵或擁有「神人型」/「TS」特徵的數碼寶貝的DP值+3000。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只特征中包含“兽”或拥有“神人型”/“TS”特征的数码宝贝DP+3000。",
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
        // D1: the win-DETERMINATION event — fires on the Q6324 security-battle and Q6327
        // prevented-deletion wins too (winner must still be on the field, Q6337 family).
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_battle_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEASTKIN: CardDef = CardDef {
        number: "T-BK",
        name: "Beastkinmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    static SHAMAN: CardDef = CardDef {
        number: "T-SHA",
        name: "シャーマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        // The trait predicate: Beastkin/Shaman in, Sea Animal/plain out; the attribute cell is a trait too (§2-3-2).
        assert!(buff_target(&crate::LiveCard::loose(&BEASTKIN)));
        assert!(buff_target(&crate::LiveCard::loose(&SHAMAN)));
        assert!(
            buff_target(&crate::LiveCard::loose(&CARD)),
            "Grizzlymon's own [Beast] qualifies"
        );
        assert!(
            !buff_target(&crate::LiveCard::loose(&SEA)),
            "[Sea Animal] is excluded"
        );
        assert!(!buff_target(&crate::LiveCard::loose(&PLAIN)));
    }

    // [On Play]: the candidate set follows the EN enumeration (Sea Animal / plain excluded);
    // the picked Digimon gets +3000 until the opponent's turn ends.
    #[test]
    fn on_play_buffs_trait_matching_digimon() {
        let reg = Registry::new(vec![&CARD, &BEASTKIN, &SEA, &SHAMAN, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-051".into()];
        g.players[0].battle.push(inst(1, &["T-BK"], false));
        g.players[0].battle.push(inst(2, &["T-SEA"], false));
        g.players[0].battle.push(inst(3, &["T-SHA"], false));
        g.players[0].battle.push(inst(4, &["T-PL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&1) && options.contains(&3));
                    assert!(
                        options.contains(&40),
                        "the fresh Grizzlymon ([Beast]) qualifies"
                    );
                    assert!(!options.contains(&2), "[Sea Animal] excluded");
                    assert!(!options.contains(&4), "no matching trait");
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000 + 3000);
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            4000,
            "only the picked one is buffed"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Grizzlymon buffs a qualifying Digimon.
    #[test]
    fn when_digivolving_buffs_trait_matching_digimon() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &BEASTKIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"], false));
        g.players[0].battle.push(inst(2, &["T-BK"], false));
        g.players[0].hand = vec!["BT25-051".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000 + 3000);
    }

    // Inherited [All Turns][OPT]: the carrier wins a battle (and survives) → draw 1 (mandatory).
    #[test]
    fn inherited_win_battle_draws_one() {
        let reg = Registry::new(vec![&CARD, &BIG, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-051", "T-BIG"], false)); // buried carrier
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended 2000 target
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the target was deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ fired on the battle win"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }
}
