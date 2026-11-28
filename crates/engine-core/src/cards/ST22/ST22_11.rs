//! ST22-11 Defense Plug-In F（防御プラグインF） (防御プラグインF) — Black Option, play cost 3, [Plug-In].
//! Effect: While you have a Tamer, you can ignore this card's color requirements.
//!         [Security] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, add this card to
//!         the hand.
//!         [Main] You may link this card to 1 of your Digimon without paying the cost. Then,
//!         until your opponent's turn ends, 1 of your Digimon gains ＜Reboot＞ and +3000 DP.
//!         [Link DP] +2000 DP
//!         [Link Condition] ＜Link＞ Lv. 3 or higher: Cost 2 (Plug this card from the hand or
//!         battle area sideways into the specified Digimon in the battle area.)
//!         [Link Effect] ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Inherited: (none)
//! ja: 自分のテイマーがいる間、このカードは色条件を無視できる。【セキュリティ】相手のデジモン1体を
//!     ≪退化2≫。その後、このカードを手札に加える。【メイン】このカードを自分のデジモン1体に
//!     コストを支払わずにリンクできる。その後、相手のターン終了まで、自分のデジモン1体は
//!     ≪再起動≫を得て、DP+3000。[リンク中効果]≪ブロッカー≫

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_11::GRANT_PROMPT;
use crate::decision::prompt::catalog::st22_11::SEC_DEDIG_PROMPT;

/// `[Main]`: gated free self-link, then 1 of your Digimon gains ＜Reboot＞ and +3000 DP until
/// the opponent's turn ends.
fn main_link_then_grant(ctx: &ActivationCtx) -> RunResult {
    if let Some(target) = main_gated_self_link(ctx, "ST22-11")? {
        return Ok(Outcome::then_sequence(
            vec![Op::LinkThisCard { target }],
            |ctx, _| grant_after_link(ctx),
        ));
    }
    grant_after_link(ctx)
}

fn grant_after_link(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, …" — ja 「その後」: runs whether or not the link happened. Mandatory pick;
    // no own Digimon ⇒ the clause fizzles.
    if let Some(t) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PROMPT)? {
        let duration = until_their_turn_end(ctx);
        ops.push(Op::GrantKeyword {
            targets: vec![t.clone()],
            keyword: Kw::Reboot,
            duration: duration.clone(),
        });
        ops.push(Op::ModifyDp {
            iid: t,
            delta: 3000,
            duration,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[Security]`: ＜De-Digivolve 2＞ 1 opponent Digimon, then add this card to the hand.
fn security_dedigivolve(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DEDIG_PROMPT)?
    {
        ops.push(Op::DeDigivolve { iid: t, max: 2 });
    }
    // "Then, add this card to the hand." — unconditional.
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-11",
    name: "防御プラグインF",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::PLUG_IN],
    link: Some(LinkReq {
        min_level: Some(3),
        traits: &[],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may link this card to 1 of your Digimon without paying the cost. Then, until your opponent's turn ends, 1 of your Digimon gains ＜Reboot＞ and +3000 DP.",
                "【メイン】このカードを自分のデジモン1体にコストを支払わずにリンクできる。その後、相手のターン終了まで、自分のデジモン1体は≪再起動≫を得て、DP+3000。",
                "【主要】這張卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。之後，在對方回合結束前，我方1隻數碼寶貝獲得《再起動》、DP值+3000。",
                "【主要】可以不支付费用将此卡牌与我方的1只数码宝贝链接。此后，直到对方的回合结束为止，我方的1只数码宝贝获得《重启》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, add this card to the hand.",
                "【セキュリティ】相手のデジモン1体を≪退化2≫。その後、このカードを手札に加える。",
                "【安全區】將對方1隻數碼寶貝《退化2》。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝《退化2》。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_dedigivolve(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_link_then_grant(ctx),
        }),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK4: CardDef = CardDef {
        number: "T-BLK4",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Championmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Ultimatemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLACK4, &LV3, &LV4, &LV5])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Security]: ＜De-Digivolve 2＞ trashes the top two digivolutions of the attacker
    // (stopping at the Lv.3 base, §16-12), then the card returns to its owner's hand.
    #[test]
    fn security_dedigivolves_two_then_returns_to_hand() {
        let reg = reg();
        let mut g = game();
        // Attacker stack bottom→top: Lv.3, Lv.4, Lv.5 (the active top).
        g.players[0]
            .battle
            .push(inst(1, &["T-LV3", "T-LV4", "T-LV5"]));
        g.players[1].security = vec!["ST22-11".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        // §16-12: declare 1..2 (the Lv.3 base bounds it); the maximum is the old behaviour.
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-LV3".to_string()],
            "both digivolutions trashed; the Lv.3 base remains"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LV5".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LV4".to_string())
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"ST22-11".to_string())
        );
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST22-11".to_string())
        );
    }

    // [Main]: the link attaches and the Then-clause grants ＜Reboot＞ + 3000 DP until the
    // opponent's turn ends; with the link on the same Digimon the effective DP stacks the
    // pump AND the +2000 [Link DP].
    #[test]
    fn main_link_then_reboot_and_pump() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["ST22-11".into()];
        g.players[0].battle.push(inst(1, &["T-BLK4"])); // 3000 base, black (§4-22 source)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // link gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // link target
        assert_eq!(
            e.game().players[0].battle[0].links(),
            vec!["ST22-11".to_string()]
        );
        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 5000);
        assert!(crate::has_keyword(e.game(), &reg, 1, Property::Blocker));
        assert!(!crate::has_keyword(e.game(), &reg, 1, Property::Reboot));
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // grant target
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].links(), vec!["ST22-11".to_string()]);
        assert!(crate::has_keyword(c, &reg, 1, Property::Reboot));
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "3000 base + 3000 pump + 2000 link DP"
        );
        assert!(
            c.players[0].battle[0].buffs().iter().any(|b| {
                b.kind == BuffKind::Dp(3000) && b.duration == crate::DurationData::UntilNextTurn
            }),
            "\"until your opponent's turn ends\" fired on your turn = UntilNextTurn"
        );
    }

    // [Link Effect] ＜Blocker＞ is live ONLY while this card sits in a Digimon's links —
    // §12-1 block eligibility reads the host's has_keyword(Blocker).
    #[test]
    fn blocker_live_only_while_linked() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BLK4"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no link card → no ＜Blocker＞ → can't block"
        );
        g.players[0].battle[0].links_mut().push("ST22-11".into());
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "linked → ＜Blocker＞ live → can block at blocker timing"
        );
    }
}
