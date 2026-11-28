//! EX12-024 Garurumon（ガルルモン） — Digimon / Blue·Purple / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Beast]/[NSo]/[VB].
//! Digivolve: Blue·Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name or w/[NSo]/[VB]
//!     trait: Cost 2.
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Attacking] [Once Per Turn] Return 1 of your opponent's level 4 or lower
//!     Digimon to the hand.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! [Security] (none)
//!
//! - digivolve: printed Blue·Purple Lv.3 cost 3 = two single-colour OR lines (§4-24); the SDC
//!   "Lv.3 w/[Gabumon] in name or w/[NSo]/[VB] trait: Cost 2" = three OR lines, EACH bound to
//!   Lv.3 (ja「名称に「ガブモン」を含むLv.3/特徴「NSo」/「VB」を持つLv.3」): a §2-3-1-3
//!   name-CONTAINS [Gabumon] line + an [NSo]-trait line + a [VB]-trait line. NSo, NOT NSp — the
//!   Garurumon archetype trait.
//! - printed ＜Jamming＞ (`Property::Jamming` — the §16 security-battle no-delete is engine-fixed).
//! - effect[0] `[On Play][When Attacking][Once Per Turn]`: ONE box on BOTH self-triggers under a
//!   single §15-14-1 key → `When::WhenPlayedOrAttacking` (the BT24-013 dual-event pattern; two
//!   registrations would allow a play→attack double fire). MANDATORY: return 1 opponent Digimon
//!   of EFFECTIVE level ≤4 to the hand (`Op::ReturnToHand`; §4-7-8 its under-cards are trashed).
//!   No candidate ⇒ no prompt.
//! - inherited `[When Attacking][Once Per Turn]`: the shared `draw_one_then_trash_one`
//!   (＜Draw 1＞ then mandatory trash-1; the just-drawn card is a legal trash candidate).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_024::BOUNCE_PICK;

/// `[On Play][When Attacking][OPT]`: return 1 opponent Lv.4-or-lower Digimon to the hand.
fn bounce_low_level(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &BOUNCE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-024",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24: the printed Blue·Purple Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.3 w/[Gabumon] in name (§2-3-1-3 name-contains) …
        DigivolveReq {
            name: Some("ガブモン"),
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // … OR a Lv.3 with the [NSo] trait (NSo, not NSp) …
        DigivolveReq {
            level: Some(3),
            traits: &["NSo"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // … OR a Lv.3 with the [VB] trait.
        DigivolveReq {
            level: Some(3),
            traits: &["VB"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::NSO,
        crate::TypeTrait::VB,
    ],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn]",
                "【登場時】【アタック時】[ターン1回]",
                "【登場時】【攻擊時】［每回合1次］",
                "【登场时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] [Once Per Turn] Return 1 of your opponent's level 4 or lower Digimon to the hand.",
                "【登場時】【アタック時】[ターン1回]Lv.4以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【攻擊時】［每回合1次］將對方1隻Lv.4以下的數碼寶貝放回手牌。",
                "【登场时】【攻击时】[每回合1次]将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
    ],
    effects: &[
        // ONE printed box on both [On Play] and [When Attacking] under a single OPT key.
        Effect::new(
            When::WhenPlayedOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| bounce_low_level(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static B5: CardDef = CardDef {
        number: "T-B5",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [On Play]: bounces the Lv.3 to the opponent's hand; the Lv.5 is not a legal target.
    #[test]
    fn on_play_bounces_level_four_or_lower_only() {
        let reg = Registry::new(vec![&CARD, &L3, &L5]);
        let mut g = base_game();
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].battle.push(inst(11, &["T-L5"]));
        g.players[0].hand = vec!["EX12-024".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 stays (not a target)"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L3"),
            "returned to the OWNER's hand"
        );
    }

    // [When Attacking]: the same single box fires on the attack declaration too.
    #[test]
    fn when_attacking_bounces() {
        let reg = Registry::new(vec![&CARD, &L3, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-024"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "the Lv.3 was bounced during the attack"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L3"),
            "into the opponent's hand"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack proceeded to the security check"
        );
    }

    // Inherited [When Attacking][OPT] while buried: ＜Draw 1＞ then trash 1 (net hand unchanged).
    #[test]
    fn inherited_draws_then_trashes() {
        let reg = Registry::new(vec![&CARD, &B5, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-024", "T-B5"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2, "drew 1 and trashed 1");
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "the trashed card landed in the trash"
        );
    }
}
