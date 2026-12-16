"""Test the key-renaming preprocessor."""

import unittest

from apconf import preprocess_config


class TestPreprocessor(unittest.TestCase):
    """A renamed key is taken out at every depth."""

    def test_nested_under_a_renamed_key(self):
        """A value under a renamed key is processed alike."""
        config = {"a_desc": {"b_desc": 1, "c": 2}, "d": [{"e_desc": 3}]}
        preprocess_config.preprocessor(
            key_filter=lambda key: key.endswith("_desc"),
            key_transformer=lambda key: key[:-len("_desc")],
            value_transformer=lambda value: value,
            keep_filt_keys=False)(config)
        self.assertEqual(
            config, {"a": {"b": 1, "c": 2}, "d": [{"e": 3}]})


if __name__ == '__main__':
    unittest.main()
