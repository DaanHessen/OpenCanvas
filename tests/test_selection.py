from opencanvas.selection import crop_loss_fraction


def test_exact_ratio_has_no_loss():
    assert crop_loss_fraction(1600, 1000, 1.6) == 0.0


def test_portrait_is_rejected_by_strict_policy():
    assert crop_loss_fraction(1000, 1600, 1.6) > 0.5


def test_near_ratio_has_small_loss():
    assert crop_loss_fraction(1500, 1000, 1.6) < 0.08
