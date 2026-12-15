import unittest
from audit_tinyasr import index, spell

class AuditTests(unittest.TestCase):
    def test_word_boundaries_and_case(self):
        p = [(1, "▁А"), (2, "да"), (3, "▁хук"), (4, "▁х"), (5, "ук")]
        self.assertIsNone(spell("ада хук", index(p)))
        self.assertEqual(spell("ада хук", index(p, True)), [1, 2, 3])
        self.assertIsNone(spell("ада хекс", index(p, True)))
        self.assertIsNone(spell("адахук", index(p, True)))
        self.assertIsNone(spell("ада хук", index([(1, "▁ада"), (2, "хук")])))

if __name__ == "__main__":
    unittest.main()
