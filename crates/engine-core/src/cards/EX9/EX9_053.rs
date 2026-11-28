//! EX9-053 Mamemon（マメモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Mutant/DM/Ver.1, Data.
//! Digivolve: Black cost 3 from Lv.4.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3.
//! Effect: ＜Collision＞
//!         [On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost
//!         4 or lower [DM] trait card among them without paying the cost. For each of this Digimon's
//!         face-down digivolution cards, add 1 to this effect's play cost maximum. Return the rest to
//!         the bottom of the deck.
//! Inherited: [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Security: (none)
//!
//! References: Q4807.

use crate::card_query::catalog::ex9_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_053::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex9_053::PLAY_FREE_GATE;

/// `[On Play][When Digivolving]`: reveal top 3, optionally play 1 [DM] card with play cost ≤ (4 +
/// face-down count) free, rest to deck bottom.
fn reveal_play_dm(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "add 1 to this effect's play cost maximum for each face-down digivolution card" → cap = 4 + N.
    let cap = 4 + facedown_digivolution_count(ctx.game, me) as i32;
    let n: u8 = 3;
    Ok(Outcome::reveal(
        p,
        n,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Q4807: [DM] trait card — Digimon OR Tamer — with play cost ≤ cap. Optional "you may
            // play" — labeled (min 0) so declining is clear.
            let play_offsets = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    |d| d.matches_trait(&query::TRAIT_EXACT_DM) && d.is_play_cost_at_most(cap),
                    0,
                    1,
                    &PLAY_FREE_GATE,
                ),
            )?;
            Ok(Outcome::Sequence(vec![
                Op::Simultaneous(Simultaneous::PlayWithoutPaying {
                    sources: play_offsets
                        .into_iter()
                        .map(|offset| PlaySource::Revealed {
                            batch: batch.clone(),
                            offset,
                        })
                        .collect(),
                    trigger_on_play: true,
                    enters_suspended: false,
                    then_grant: None,
                }),
                Op::RouteRevealed {
                    batch,
                    routes: vec![],
                    rest: RevealRemainder::DeckBottom,
                },
            ]))
        },
    ))
}

/// Inherited `[When Attacking][OPT]`: ＜De-Digivolve 1＞ 1 of your opponent's Digimon (mandatory pick).
fn inherited_dedigivolve(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-053",
    name: "マメモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[DM] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MUTANT,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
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
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 4 or lower [DM] trait card among them without paying the cost. For each of this Digimon's face-down digivolution cards, add 1 to this effect's play cost maximum. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「DM」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。このデジモンの裏向きの進化元1枚ごとに、この効果の登場コスト上限+1。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「DM」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。此數碼寶貝每有1張背面朝上的進化元卡，此效果的登場消耗值上限+1。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“DM”特征且登场费用不高于4的卡牌。此数码宝贝每持有1张正面朝下的进化源，此效果的登场费用上限+1。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| reveal_play_dm(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_play_dm(ctx),
            },
        ),
        // Inherited [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 opponent Digimon.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_dedigivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A play-cost-4 [DM] Digimon (playable at cap 4).
    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dm4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A play-cost-5 [DM] Digimon (over the base cap 4; playable only when cap grows to 5).
    static DM5: CardDef = CardDef {
        number: "T-DM5",
        name: "Dm5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A black Lv.4 to digivolve EX9-053 off (its printed Black-Lv.4 line).
    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// The top card EX9-053 sits under, so its INHERITED box is the one that fires.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// An Option in security: it checks without opening a §13-1-8-3 battle.
    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &DM4, &DM5, &VANILLA, &UNDER, &SRC4, &HOST, &SEC_OPT,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // Base cap 4 (no face-down): only the play-cost-4 [DM] card is a candidate; the play-cost-5 [DM]
    // and the vanilla are NOT — the chosen card is played free and the rest go to the deck bottom.
    #[test]
    fn reveal_plays_dm_within_base_cap() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-053".into()];
        // The deck's TAIL is its top, so the revealed 3 are DM5, DM4, vanilla.
        g.players[0].deck = vec!["T-VAN".into(), "T-DM4".into(), "T-DM5".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])], // the single candidate: DM4
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM4")),
            "the play-cost-4 [DM] card entered play"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the other two went to the bottom"
        );
        assert!(!c.players[0].deck.iter().any(|x| x == "T-DM4"));
        assert_eq!(c.memory, 10 - 7, "only EX9-053's own cost was paid");
    }

    // Declining the "you may" plays nothing; all 3 revealed cards go back to the bottom.
    #[test]
    fn declining_plays_nothing_and_returns_all_three() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-053".into()];
        g.players[0].deck = vec!["T-VAN".into(), "T-DM4".into(), "T-DM5".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![]), Answer::Indices(vec![0, 1, 2])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "only EX9-053 itself is in play"
        );
    }

    // 1 face-down card raises the cap to 5 → the play-cost-5 [DM] becomes a candidate too, and it
    // is the first one offered.
    #[test]
    fn facedown_raises_cost_cap() {
        let reg = registry();
        let mut g = base_game();
        let mut src = inst(1, &["T-S4"]);
        src.set_facedown_digivolution(vec!["T-UNDER".into()]); // carries over ⇒ cap = 4 + 1 = 5
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-053".into()];
        // 3 to reveal + 1 for the §8-1-3 digivolve draw. Either resolution order leaves DM5 as
        // candidate #0, since the extra vanilla is never a candidate.
        g.players[0].deck = vec![
            "T-VAN".into(),
            "T-DM4".into(),
            "T-DM5".into(),
            "T-VAN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0]), Answer::Indices(vec![0, 1])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM5")),
            "the play-cost-5 [DM] card is playable once the cap grew to 5"
        );
    }

    // Inherited [When Attacking]: De-Digivolve 1 the picked opponent Digimon.
    #[test]
    fn inherited_dedigivolves_opp() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-053", "T-HOST"])); // EX9-053 buried ⇒ inherited box
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-DM5"])); // Lv.4 top ⇒ de-digivolvable
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the board");
        assert_eq!(
            victim.stack(),
            vec!["T-UNDER".to_string()],
            "＜De-Digivolve 1＞ removed the top card"
        );
    }
}
